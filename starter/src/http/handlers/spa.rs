use taoh::container::Inject;
use taoh::plugin::PluginRegistry;
use taoh::prelude::*;
use taoh::view::View;

use crate::http::handlers::app_info::AppBootstrap;

pub async fn show(registry: Inject<PluginRegistry>, request: Request) -> View {
    let bootstrap = AppBootstrap::from_request(&request, &registry);

    view("app", data! { bootstrap })
}
