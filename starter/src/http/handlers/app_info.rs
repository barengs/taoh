use serde::Serialize;
use taoh::container::Inject;
use taoh::plugin::{PluginMeta, PluginRegistry};
use taoh::prelude::*;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBootstrap {
    pub name: String,
    pub taoh_version: &'static str,
    pub environment: String,
    pub status: Option<String>,
    pub plugins: Vec<PluginMeta>,
}

impl AppBootstrap {
    pub fn from_request(request: &Request, registry: &PluginRegistry) -> Self {
        let config = taoh::config();
        let is_production = config.app.env.is_production();

        Self {
            name: config.app.name.clone(),
            taoh_version: if is_production { "" } else { taoh::VERSION },
            environment: config.app.env.to_string(),
            status: request
                .session()
                .ok()
                .and_then(|session| session.get::<String>("status")),
            plugins: if is_production {
                Vec::new()
            } else {
                registry.all().to_vec()
            },
        }
    }
}

pub async fn show(registry: Inject<PluginRegistry>, request: Request) -> Json<AppBootstrap> {
    Json(AppBootstrap::from_request(&request, &registry))
}
