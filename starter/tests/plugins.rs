use taoh::plugin::PluginRegistry;
use taoh::testing::prelude::*;

#[taoh::test]
async fn system_info_plugin_is_registered_and_serves_its_endpoint(app: Application) {
    let registry = app.resolve::<PluginRegistry>().await;

    assert!(registry.has("system-info"));
    assert_eq!(registry.get("system-info").map(|plugin| plugin.version), Some("0.1.0"));

    app.get("/api/plugins/system-info")
        .await
        .assert_ok()
        .assert_json_path("taohVersion", taoh::VERSION)
        .assert_json_path("pluginCount", 1);
}

#[taoh::test]
async fn bootstrap_endpoint_includes_active_plugins(app: Application) {
    app.get("/api/bootstrap")
        .await
        .assert_ok()
        .assert_json_path("plugins.0.id", "system-info");
}
