use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use serde::Serialize;
use taoh::container::{Container, Inject, Registrar};
use taoh::db::{self, QueryInfo};
use taoh::http::{Next, StatusCode, middleware};
use taoh::plugin::{Plugin, PluginMeta};
use taoh::prelude::*;

const MAX_PROFILED_REQUESTS: usize = 30;
const N_PLUS_ONE_THRESHOLD: usize = 3;

tokio::task_local! {
    static ACTIVE_QUERIES: Arc<Mutex<Vec<ProfiledQuery>>>;
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfiledQuery {
    pub sql: String,
    pub normalized_sql: String,
    pub connection: String,
    pub driver: String,
    pub duration_ms: f64,
    pub location: String,
    pub slow: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NPlusOneWarning {
    pub normalized_sql: String,
    pub count: usize,
    pub total_duration_ms: f64,
    pub sample_location: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestProfile {
    pub id: u64,
    pub timestamp: String,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub duration_ms: f64,
    pub sql_count: usize,
    pub sql_duration_ms: f64,
    pub queries: Vec<ProfiledQuery>,
    pub n_plus_one: Vec<NPlusOneWarning>,
}

#[derive(Debug, Clone, Default)]
pub struct DebugbarStore {
    inner: Arc<Mutex<VecDeque<RequestProfile>>>,
    next_id: Arc<AtomicU64>,
}

impl DebugbarStore {
    pub fn record(&self, mut profile: RequestProfile) {
        profile.id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.push_front(profile);
        while guard.len() > MAX_PROFILED_REQUESTS {
            guard.pop_back();
        }
    }

    #[must_use]
    pub fn recent(&self) -> Vec<RequestProfile> {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.iter().cloned().collect()
    }

    pub fn clear(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.clear();
    }
}

/// Normalize SQL placeholders and simple literals so repeated queries with
/// different parameter values collapse to the same fingerprint for N+1 detection.
#[must_use]
pub fn normalize_sql(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let bytes = sql.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'\'' => {
                out.push('?');
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\'' {
                        if i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
                            i += 2;
                            continue;
                        }
                        i += 1;
                        break;
                    }
                    i += 1;
                }
            }
            b'$' if i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() => {
                out.push('?');
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            b'0'..=b'9' => {
                let prev_ident = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
                if prev_ident {
                    out.push(bytes[i] as char);
                    i += 1;
                } else {
                    out.push('?');
                    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                        i += 1;
                    }
                }
            }
            b if b.is_ascii_whitespace() => {
                if !out.ends_with(' ') && !out.is_empty() {
                    out.push(' ');
                }
                i += 1;
            }
            b => {
                out.push(b as char);
                i += 1;
            }
        }
    }

    out.trim().to_owned()
}

fn detect_n_plus_one(queries: &[ProfiledQuery]) -> Vec<NPlusOneWarning> {
    let mut counts: HashMap<&str, (usize, f64, &str)> = HashMap::new();
    for query in queries {
        let entry = counts
            .entry(query.normalized_sql.as_str())
            .or_insert((0, 0.0, query.location.as_str()));
        entry.0 += 1;
        entry.1 += query.duration_ms;
    }

    let mut warnings: Vec<NPlusOneWarning> = counts
        .into_iter()
        .filter(|(_, (count, _, _))| *count >= N_PLUS_ONE_THRESHOLD)
        .map(|(normalized_sql, (count, total_duration_ms, sample_location))| NPlusOneWarning {
            normalized_sql: normalized_sql.to_owned(),
            count,
            total_duration_ms: (total_duration_ms * 100.0).round() / 100.0,
            sample_location: sample_location.to_owned(),
        })
        .collect();

    warnings.sort_by_key(|a| std::cmp::Reverse(a.count));
    warnings
}

fn is_enabled() -> bool {
    let cfg = taoh::config();
    cfg.app.debug && !cfg.app.env.is_production()
}

fn should_skip_path(path: &str) -> bool {
    path.starts_with("/api/_taoh/debugbar")
        || path.starts_with("/build/")
        || path.starts_with("/assets/")
        || path == "/favicon.ico"
        || path == "/up"
}

fn record_query_into_active_scope(info: &QueryInfo) {
    let _ = ACTIVE_QUERIES.try_with(|buffer| {
        let duration_ms = (info.elapsed.as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
        let query = ProfiledQuery {
            sql: info.sql.clone(),
            normalized_sql: normalize_sql(&info.sql),
            connection: info.connection.clone(),
            driver: info.driver.to_string(),
            duration_ms,
            location: format!("{}:{}", info.location.file(), info.location.line()),
            slow: duration_ms >= 50.0,
        };
        let mut guard = buffer.lock().unwrap_or_else(PoisonError::into_inner);
        guard.push(query);
    });
}

#[middleware]
pub async fn debugbar_profiler(request: Request, next: Next) -> Response {
    if !is_enabled() {
        return next.run(request).await;
    }

    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    if should_skip_path(&path) {
        return next.run(request).await;
    }

    let queries = Arc::new(Mutex::new(Vec::<ProfiledQuery>::new()));
    let started = Instant::now();

    let mut response = ACTIVE_QUERIES
        .scope(Arc::clone(&queries), async move { next.run(request).await })
        .await;

    let duration_ms = (started.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
    let captured = queries.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let sql_count = captured.len();
    let sql_duration_ms = (captured.iter().map(|q| q.duration_ms).sum::<f64>() * 100.0).round() / 100.0;
    let n_plus_one = detect_n_plus_one(&captured);
    let status = response.status().as_u16();

    if let Ok(store) = taoh::resolve::<DebugbarStore>().await {
        store.record(RequestProfile {
            id: 0,
            timestamp: taoh::now().to_string(),
            method,
            path,
            status,
            duration_ms,
            sql_count,
            sql_duration_ms,
            queries: captured,
            n_plus_one,
        });
    }

    if let Ok(val) = format!("{duration_ms:.2}").parse() {
        response.headers_mut().insert("x-taoh-duration-ms", val);
    }
    if let Ok(val) = sql_count.to_string().parse() {
        response.headers_mut().insert("x-taoh-queries", val);
    }

    response
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DebugbarPayload {
    enabled: bool,
    environment: String,
    taoh_version: &'static str,
    requests: Vec<RequestProfile>,
}

async fn index(store: Inject<DebugbarStore>) -> Response {
    if !is_enabled() {
        return StatusCode::NOT_FOUND.into_response();
    }

    let cfg = taoh::config();
    Json(DebugbarPayload {
        enabled: true,
        environment: cfg.app.env.to_string(),
        taoh_version: env!("CARGO_PKG_VERSION"),
        requests: store.recent(),
    })
    .into_response()
}

async fn clear(store: Inject<DebugbarStore>) -> Response {
    if !is_enabled() {
        return StatusCode::NOT_FOUND.into_response();
    }

    store.clear();
    StatusCode::NO_CONTENT.into_response()
}

/// Development-only Debugbar & SQL Query Profiler plugin.
///
/// Automatically disabled when `APP_DEBUG=false` or `APP_ENV=production`.
pub struct DebugbarPlugin;

impl Plugin for DebugbarPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "debugbar",
            name: "Dev Debugbar & SQL Profiler",
            version: "0.1.0",
            description: "Captures per-request SQL queries, timing, and N+1 warnings in development mode.",
        }
    }

    fn register(&self, app: &mut Registrar) {
        let _ = app.builder::<DebugbarStore>();
        app.routing().web(|route| {
            route.prefix("/api/_taoh/debugbar").group(|route| {
                route.get("/", index);
                route.delete("/", clear);
            });
        });
    }

    async fn boot(&self, _app: &Container) -> taoh::Result<()> {
        if is_enabled() {
            db::listen(record_query_into_active_scope);
        }
        Ok(())
    }
}
