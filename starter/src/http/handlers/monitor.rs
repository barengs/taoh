use serde::Serialize;
use taoh::auth::Authenticated;
use taoh::container::Inject;
use taoh::db::{self, col};
use taoh::plugin::{PluginMeta, PluginRegistry};
use taoh::prelude::*;
use taoh::routing::Params;

use crate::models::User;

#[derive(Debug, Clone, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FailedJobSummary {
    pub id: i64,
    pub queue: String,
    pub failed_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMonitorPayload {
    pub app: String,
    pub environment: String,
    pub taoh_version: &'static str,
    pub database_ok: bool,
    pub pending_jobs: i64,
    pub failed_jobs: i64,
    pub recent_failed_jobs: Vec<FailedJobSummary>,
    pub plugins: Vec<PluginMeta>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeSnapshot {
    pub user_id: u64,
    pub channel: String,
    pub server_time: String,
    pub pending_jobs: i64,
    pub failed_jobs: i64,
    pub plugin_count: usize,
}

async fn count_table_rows(table_name: &str) -> i64 {
    db::table(table_name).count().await.unwrap_or(0) as i64
}

pub async fn show(plugins: Inject<PluginRegistry>) -> taoh::Result<Json<SystemMonitorPayload>> {
    let config = taoh::config();
    let database_ok = db::table("users").count().await.is_ok();
    let pending_jobs = count_table_rows("jobs").await;
    let failed_jobs = count_table_rows("failed_jobs").await;

    let recent_failed_jobs = db::table("failed_jobs")
        .select(["id", "queue", "failed_at"])
        .order_by("id")
        .limit(20)
        .get::<FailedJobSummary>()
        .await
        .unwrap_or_default();

    Ok(Json(SystemMonitorPayload {
        app: config.app.name.clone(),
        environment: config.app.env.to_string(),
        taoh_version: taoh::VERSION,
        database_ok,
        pending_jobs,
        failed_jobs,
        recent_failed_jobs,
        plugins: plugins.all().to_vec(),
    }))
}

pub async fn destroy_failed_job(Params(id): Params<i64>) -> taoh::Result<Response> {
    let deleted = db::table("failed_jobs").filter(col("id").eq(id)).delete().await?;
    if deleted == 0 {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn realtime_snapshot(
    plugins: Inject<PluginRegistry>,
    Authenticated(user): Authenticated<User>,
) -> taoh::Result<Json<RealtimeSnapshot>> {
    Ok(Json(RealtimeSnapshot {
        user_id: user.id,
        channel: format!("private-users.{}", user.id),
        server_time: taoh::now().to_string(),
        pending_jobs: count_table_rows("jobs").await,
        failed_jobs: count_table_rows("failed_jobs").await,
        plugin_count: plugins.len(),
    }))
}
