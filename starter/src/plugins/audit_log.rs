use serde::Serialize;
use taoh::auth::Authenticate;
use taoh::container::Registrar;
use taoh::db::{self, values};
use taoh::plugin::{Plugin, PluginMeta};
use taoh::prelude::*;
use taoh::schedule::Schedule;

use crate::http::middleware::require_permission;

#[derive(Debug, Clone, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogEntry {
    pub id: i64,
    pub actor_id: Option<i64>,
    pub action: String,
    pub subject: Option<String>,
    pub metadata: String,
}

/// Official reference plugin for persisting application audit events.
pub struct AuditLogPlugin;

impl AuditLogPlugin {
    /// Record an audit log entry into the `audit_logs` table.
    pub async fn record(
        actor_id: Option<u64>,
        action: &str,
        subject: Option<&str>,
        metadata: serde_json::Value,
    ) -> taoh::Result<()> {
        let now = taoh::now();
        let meta_json = serde_json::to_string(&metadata)?;
        db::table("audit_logs")
            .insert(values! {
                actor_id: actor_id.map(|id| id as i64),
                action: action,
                subject: subject,
                metadata: meta_json,
                created_at: &now,
                updated_at: &now,
            })
            .await?;
        Ok(())
    }
}

impl Plugin for AuditLogPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "audit-log",
            name: "Audit Log",
            version: "0.1.0",
            description: "Records user and system activities in audit_logs and exposes /api/plugins/audit-log.",
        }
    }

    fn schedule(&self, schedule: &mut Schedule) {
        schedule
            .call(|| async {
                tracing::debug!("audit-log daily housekeeping tick");
            })
            .name("plugin:audit-log:housekeeping")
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

async fn index() -> taoh::Result<Json<Vec<AuditLogEntry>>> {
    let entries = db::table("audit_logs")
        .select(["id", "actor_id", "action", "subject", "metadata"])
        .order_by("id")
        .limit(50)
        .get::<AuditLogEntry>()
        .await?;

    Ok(Json(entries))
}
