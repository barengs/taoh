use serde_json::json;
use taoh::container::{Inject, Registrar};
use taoh::plugin::{Plugin, PluginMeta, PluginRegistry};
use taoh::prelude::*;

/// Example built-in plugin demonstrating how to extend a Taoh application
/// with API endpoints and inspect active plugins via `Inject<PluginRegistry>`.
pub struct SystemInfoPlugin;

impl Plugin for SystemInfoPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "system-info",
            name: "System Info",
            version: "0.1.0",
            description: "Exposes runtime metadata and active plugins under /api/plugins/system-info.",
        }
    }

    fn register(&self, app: &mut Registrar) {
        app.routing().api(|route| {
            route.get("/plugins/system-info", show);
        });
    }
}

async fn show(plugins: Inject<PluginRegistry>) -> Json<serde_json::Value> {
    let config = taoh::config();

    if config.app.env.is_production() {
        return Json(json!({
            "app": config.app.name,
            "status": "ok",
        }));
    }

    Json(json!({
        "app": config.app.name,
        "environment": config.app.env.as_str(),
        "taohVersion": taoh::VERSION,
        "pluginCount": plugins.len(),
        "plugins": plugins.all(),
    }))
}
