use taoh::foundation::ApplicationBuilder;
use taoh::{Application, model};

use crate::http::middleware::{example_middleware, security_headers};
use crate::models::User;
use crate::plugins;
use crate::routes;

taoh::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(taoh::db::schema!("database/schema"))
        .with_plugins(|plugins| {
            plugins
                .add(plugins::SystemInfoPlugin)
                .add(plugins::AuditLogPlugin)
                .add(plugins::SettingsPlugin)
                .add(plugins::DebugbarPlugin)
                .add(plugins::DevMailPlugin)
                .add(plugins::RealtimePlugin);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(plugins::debugbar_profiler);
                web.append(plugins::audit_trail_middleware);
                web.append(security_headers);
                web.append(example_middleware);
            });
            middleware.api(|api| {
                api.append(plugins::debugbar_profiler);
                api.append(plugins::audit_trail_api_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
