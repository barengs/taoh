use app::models::User;
use app::plugins::{AuditLogPlugin, SettingsPlugin};
use serde_json::json;
use taoh::plugin::PluginRegistry;
use taoh::rbac::{HasRoles, Role};
use taoh::testing::prelude::*;

#[taoh::test]
async fn built_in_plugins_are_registered_and_serve_system_info(app: Application) {
    let registry = app.resolve::<PluginRegistry>().await;

    assert!(registry.has("system-info"));
    assert!(registry.has("audit-log"));
    assert!(registry.has("settings"));
    assert!(registry.has("debugbar"));
    assert!(registry.has("dev-mail"));
    assert!(registry.has("realtime"));
    assert_eq!(registry.get("system-info").map(|plugin| plugin.version), Some("0.1.0"));

    app.get("/api/plugins/system-info")
        .await
        .assert_ok()
        .assert_json_path("taohVersion", taoh::VERSION)
        .assert_json_path("pluginCount", 6);
}

#[taoh::test]
async fn bootstrap_endpoint_includes_active_plugins(app: Application) {
    app.get("/api/bootstrap")
        .await
        .assert_ok()
        .assert_json_path("plugins.0.id", "system-info");
}

#[taoh::test]
async fn audit_log_and_settings_plugins_persist_and_enforce_rbac(app: Application) -> taoh::Result<()> {
    let admin_role = Role::create_default("plugin-admin").await?;
    admin_role.sync_permissions(&["roles.view", "roles.manage"]).await?;

    let admin = User::factory().create().await?;
    admin.assign_role("plugin-admin").await?;

    AuditLogPlugin::record(Some(admin.id), "user.login", Some("User"), json!({ "ip": "127.0.0.1" })).await?;

    app.get("/api/plugins/audit-log")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("0.action", "user.login");

    app.put("/api/plugins/settings")
        .acting_as(&admin)
        .header("accept", "application/json")
        .json(json!({ "key": "site.tagline", "value": "Taoh Madura" }))
        .await
        .assert_ok()
        .assert_json_path("value", "Taoh Madura");

    assert_eq!(SettingsPlugin::get("site.tagline").await?.as_deref(), Some("Taoh Madura"));

    app.get("/api/plugins/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("0.key", "site.tagline");

    Ok(())
}
