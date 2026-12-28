use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Map, Value, json};
use taoh::auth::{Auth, Authenticate};
use taoh::container::Registrar;
use taoh::db::{self, col, values};
use taoh::http::{Next, Query, middleware};
use taoh::plugin::{Plugin, PluginMeta};
use taoh::prelude::*;
use taoh::schedule::Schedule;
use taoh::time::Timestamp;

use crate::http::middleware::require_permission;
use crate::models::User;

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "password_confirmation",
    "current_password",
    "new_password",
    "token",
    "plain_text_token",
    "access_token",
    "refresh_token",
    "token_hash",
    "remember_token",
    "secret",
    "api_key",
    "authorization",
    "cookie",
];

#[derive(Debug, Clone, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogEntry {
    pub id: i64,
    pub actor_id: Option<i64>,
    pub actor_type: String,
    pub actor_email: Option<String>,
    pub action: String,
    pub event: String,
    pub subject: Option<String>,
    pub subject_id: Option<String>,
    pub method: Option<String>,
    pub path: Option<String>,
    pub status_code: Option<i32>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub old_values: Option<String>,
    pub new_values: Option<String>,
    pub metadata: String,
    pub duration_ms: Option<i32>,
    pub created_at: Timestamp,
}

/// Fluent builder for recording structured system & domain audit trail entries.
#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub actor_id: Option<u64>,
    pub actor_type: String,
    pub actor_email: Option<String>,
    pub action: String,
    pub event: String,
    pub subject: Option<String>,
    pub subject_id: Option<String>,
    pub method: Option<String>,
    pub path: Option<String>,
    pub status_code: Option<i32>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub old_values: Option<Value>,
    pub new_values: Option<Value>,
    pub metadata: Value,
    pub duration_ms: Option<i32>,
}

impl AuditEntry {
    /// Creates a new audit entry for `action` (for example `"user.updated"` or `"order.deleted"`).
    #[must_use]
    pub fn new(action: impl Into<String>) -> Self {
        Self {
            actor_id: None,
            actor_type: "System".to_owned(),
            actor_email: None,
            action: action.into(),
            event: "custom".to_owned(),
            subject: None,
            subject_id: None,
            method: None,
            path: None,
            status_code: None,
            ip_address: None,
            user_agent: None,
            old_values: None,
            new_values: None,
            metadata: json!({}),
            duration_ms: None,
        }
    }

    #[must_use]
    pub fn event(mut self, event: impl Into<String>) -> Self {
        self.event = event.into();
        self
    }

    #[must_use]
    pub fn actor(mut self, user_id: u64, email: Option<String>) -> Self {
        self.actor_id = Some(user_id);
        self.actor_type = "User".to_owned();
        self.actor_email = email;
        self
    }

    #[must_use]
    pub fn guest(mut self) -> Self {
        self.actor_id = None;
        self.actor_type = "Guest".to_owned();
        self.actor_email = None;
        self
    }

    #[must_use]
    pub fn subject(mut self, subject: impl Into<String>, subject_id: Option<String>) -> Self {
        self.subject = Some(subject.into());
        self.subject_id = subject_id;
        self
    }

    #[must_use]
    pub fn http(
        mut self,
        method: impl Into<String>,
        path: impl Into<String>,
        status_code: u16,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> Self {
        self.method = Some(method.into());
        self.path = Some(path.into());
        self.status_code = Some(i32::from(status_code));
        self.ip_address = ip_address;
        self.user_agent = user_agent;
        self
    }

    /// Computes a minimal field-level diff between `before` and `after` and automatically
    /// redacts sensitive fields (passwords, tokens, secrets).
    #[must_use]
    pub fn diff(mut self, before: &Value, after: &Value) -> Self {
        let (old_diff, new_diff) = diff_values(before, after);
        self.old_values = Some(old_diff);
        self.new_values = Some(new_diff);
        self
    }

    #[must_use]
    pub fn old_values(mut self, value: Value) -> Self {
        self.old_values = Some(redact_sensitive_json(value));
        self
    }

    #[must_use]
    pub fn new_values(mut self, value: Value) -> Self {
        self.new_values = Some(redact_sensitive_json(value));
        self
    }

    #[must_use]
    pub fn metadata(mut self, metadata: Value) -> Self {
        self.metadata = redact_sensitive_json(metadata);
        self
    }

    #[must_use]
    pub fn duration_ms(mut self, ms: i32) -> Self {
        self.duration_ms = Some(ms);
        self
    }
}

/// Recursively redacts sensitive keys (`password`, `token`, `secret`, etc.) so
/// credentials are never persisted into the audit trail.
#[must_use]
pub fn redact_sensitive_json(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let redacted = map
                .into_iter()
                .map(|(key, val)| {
                    let lower = key.to_ascii_lowercase();
                    let is_sensitive = SENSITIVE_KEYS.iter().any(|needle| lower == *needle || lower.ends_with("_secret") || lower.ends_with("_token"));
                    if is_sensitive {
                        (key, Value::String("[REDACTED]".to_owned()))
                    } else {
                        (key, redact_sensitive_json(val))
                    }
                })
                .collect();
            Value::Object(redacted)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(redact_sensitive_json).collect()),
        other => other,
    }
}

/// Computes minimal changed fields between two JSON snapshots with automatic secret redaction.
#[must_use]
pub fn diff_values(before: &Value, after: &Value) -> (Value, Value) {
    let clean_before = redact_sensitive_json(before.clone());
    let clean_after = redact_sensitive_json(after.clone());

    match (clean_before, clean_after) {
        (Value::Object(old_map), Value::Object(new_map)) => {
            let mut old_diff = Map::new();
            let mut new_diff = Map::new();

            for (key, old_val) in &old_map {
                match new_map.get(key) {
                    Some(new_val) if new_val == old_val => {}
                    Some(new_val) => {
                        old_diff.insert(key.clone(), old_val.clone());
                        new_diff.insert(key.clone(), new_val.clone());
                    }
                    None => {
                        old_diff.insert(key.clone(), old_val.clone());
                    }
                }
            }

            for (key, new_val) in &new_map {
                if !old_map.contains_key(key) {
                    new_diff.insert(key.clone(), new_val.clone());
                }
            }

            (Value::Object(old_diff), Value::Object(new_diff))
        }
        (old_val, new_val) => (old_val, new_val),
    }
}

/// Backend Audit Trail service & plugin recording system, HTTP, and domain activities.
///
/// Intentionally exposes a pure JSON API (`GET /api/plugins/audit-log`) and Rust service API
/// without shipping an opinionated frontend UI so applications can integrate their own views.
pub struct AuditLogPlugin;

impl AuditLogPlugin {
    /// Persist a full structured [`AuditEntry`] into `audit_logs`.
    pub async fn log(entry: AuditEntry) -> taoh::Result<()> {
        let now = taoh::now();
        let meta_json = serde_json::to_string(&redact_sensitive_json(entry.metadata))?;
        let old_json = entry
            .old_values
            .map(|v| serde_json::to_string(&redact_sensitive_json(v)))
            .transpose()?;
        let new_json = entry
            .new_values
            .map(|v| serde_json::to_string(&redact_sensitive_json(v)))
            .transpose()?;

        db::table("audit_logs")
            .insert(values! {
                actor_id: entry.actor_id.map(|id| id as i64),
                actor_type: entry.actor_type.as_str(),
                actor_email: entry.actor_email.as_deref(),
                action: entry.action.as_str(),
                event: entry.event.as_str(),
                subject: entry.subject.as_deref(),
                subject_id: entry.subject_id.as_deref(),
                method: entry.method.as_deref(),
                path: entry.path.as_deref(),
                status_code: entry.status_code,
                ip_address: entry.ip_address.as_deref(),
                user_agent: entry.user_agent.as_deref(),
                old_values: old_json.as_deref(),
                new_values: new_json.as_deref(),
                metadata: meta_json.as_str(),
                duration_ms: entry.duration_ms,
                created_at: &now,
                updated_at: &now,
            })
            .await?;
        Ok(())
    }

    /// Shorthand helper to record a simple audit log entry (backwards-compatible).
    pub async fn record(
        actor_id: Option<u64>,
        action: &str,
        subject: Option<&str>,
        metadata: Value,
    ) -> taoh::Result<()> {
        let mut entry = AuditEntry::new(action).metadata(metadata);
        if let Some(id) = actor_id {
            entry = entry.actor(id, None);
        }
        if let Some(sub) = subject {
            entry = entry.subject(sub, None);
        }
        Self::log(entry).await
    }

    /// Deletes audit trail records older than `retention_days`.
    pub async fn prune_older_than(retention_days: u64) -> taoh::Result<()> {
        if retention_days == 0 {
            return Ok(());
        }
        let now: Timestamp = taoh::now().into();
        let cutoff = now - Duration::from_secs(retention_days * 24 * 60 * 60);
        let _ = db::table("audit_logs")
            .filter(col("created_at").lt(cutoff))
            .delete()
            .await?;
        Ok(())
    }
}

fn should_audit_http(method: &str, path: &str) -> bool {
    let is_mutation = matches!(method, "POST" | "PUT" | "PATCH" | "DELETE");
    if !is_mutation {
        return false;
    }
    !path.starts_with("/api/_taoh/") && !path.starts_with("/api/realtime/ping")
}

fn extract_ip(request: &Request) -> Option<String> {
    Some(request.ip().to_string())
}

fn extract_user_agent(request: &Request) -> Option<String> {
    request
        .headers()
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(240).collect())
}

/// Automatically records all mutating HTTP requests (`POST`, `PUT`, `PATCH`, `DELETE`)
/// into the `audit_logs` trail with actor identity, status code, IP, user-agent, and duration.
#[middleware]
pub async fn audit_trail_middleware(auth: Auth<User>, request: Request, next: Next) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();

    if !should_audit_http(&method, &path) {
        return next.run(request).await;
    }

    let ip = extract_ip(&request);
    let user_agent = extract_user_agent(&request);
    let actor_before = auth.user().await.ok().flatten();
    let started = Instant::now();

    let response = next.run(request).await;

    let status_code = response.status().as_u16();
    let duration_ms = i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX);
    let actor = match actor_before {
        Some(user) => Some(user),
        None => auth.user().await.ok().flatten(),
    };

    let action = format!("http.{}", method.to_ascii_lowercase());
    let mut entry = AuditEntry::new(action)
        .event("http.mutation")
        .subject("HttpRequest", Some(path.clone()))
        .http(method, path, status_code, ip, user_agent)
        .duration_ms(duration_ms);

    if let Some(user) = actor {
        entry = entry.actor(user.id, Some(user.email));
    } else {
        entry = entry.guest();
    }

    if let Err(error) = AuditLogPlugin::log(entry).await {
        tracing::warn!(%error, "failed to persist HTTP audit trail entry");
    }

    response
}

/// Stateless HTTP audit trail middleware for `/api/*` routes without session auth.
/// Automatically captures JWT `sub` when `taoh::crypt::jwt::JwtClaims` is present on the request.
#[middleware]
pub async fn audit_trail_api_middleware(request: Request, next: Next) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();

    if !should_audit_http(&method, &path) {
        return next.run(request).await;
    }

    let ip = extract_ip(&request);
    let user_agent = extract_user_agent(&request);
    let jwt_actor_id = request
        .extension::<taoh::crypt::jwt::JwtClaims>()
        .and_then(|claims| claims.sub.parse::<u64>().ok());
    let started = Instant::now();

    let response = next.run(request).await;

    let status_code = response.status().as_u16();
    let duration_ms = i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX);

    let action = format!("http.{}", method.to_ascii_lowercase());
    let mut entry = AuditEntry::new(action)
        .event("http.mutation")
        .subject("HttpRequest", Some(path.clone()))
        .http(method, path, status_code, ip, user_agent)
        .duration_ms(duration_ms);

    if let Some(user_id) = jwt_actor_id {
        entry = entry.actor(user_id, None);
    } else {
        entry = entry.guest();
    }

    if let Err(error) = AuditLogPlugin::log(entry).await {
        tracing::warn!(%error, "failed to persist API audit trail entry");
    }

    response
}

#[taoh::query]
struct AuditLogQuery {
    action: Option<String>,
    event: Option<String>,
    subject: Option<String>,
    actor_id: Option<i64>,
    limit: Option<usize>,
}

async fn index(Query(filter): Query<AuditLogQuery>) -> taoh::Result<Json<Vec<AuditLogEntry>>> {
    let limit = filter.limit.unwrap_or(50).clamp(1, 200) as u64;
    let mut query = db::table("audit_logs").select([
        "id",
        "actor_id",
        "actor_type",
        "actor_email",
        "action",
        "event",
        "subject",
        "subject_id",
        "method",
        "path",
        "status_code",
        "ip_address",
        "user_agent",
        "old_values",
        "new_values",
        "metadata",
        "duration_ms",
        "created_at",
    ]);

    if let Some(action) = filter.action.as_deref().filter(|s| !s.is_empty()) {
        query = query.filter(col("action").eq(action));
    }
    if let Some(event) = filter.event.as_deref().filter(|s| !s.is_empty()) {
        query = query.filter(col("event").eq(event));
    }
    if let Some(subject) = filter.subject.as_deref().filter(|s| !s.is_empty()) {
        query = query.filter(col("subject").eq(subject));
    }
    if let Some(actor_id) = filter.actor_id {
        query = query.filter(col("actor_id").eq(actor_id));
    }

    let mut entries = query
        .order_by("id")
        .limit(limit)
        .get::<AuditLogEntry>()
        .await?;
    entries.reverse();

    Ok(Json(entries))
}

impl Plugin for AuditLogPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "audit-log",
            name: "Audit Trail Service",
            version: "0.2.0",
            description: "Records HTTP mutations, domain diffs, and system activities in audit_logs with secret redaction.",
        }
    }

    fn schedule(&self, schedule: &mut Schedule) {
        schedule
            .call(|| async {
                let days = std::env::var("AUDIT_LOG_RETENTION_DAYS")
                    .ok()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(90);
                if let Err(error) = AuditLogPlugin::prune_older_than(days).await {
                    tracing::warn!(%error, "audit trail retention cleanup failed");
                }
            })
            .name("plugin:audit-log:retention-cleanup")
            .daily();
    }

    fn register(&self, app: &mut Registrar) {
        app.routing().web(|route| {
            route
                .prefix("/api/plugins/audit-log")
                .middleware(Authenticate)
                .group(|route| {
                    route.get("/", index).middleware(require_permission("roles.view"));
                });
        });
    }
}
