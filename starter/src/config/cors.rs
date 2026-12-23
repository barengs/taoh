use taoh::config::cors::{Allowed, Cors};
use taoh::config::{self, Env};
use taoh::time::ToSpan;

#[config::section]
fn cors(env: &Env) -> Cors {
    let origins = env
        .get::<String>("CORS_ALLOWED_ORIGINS")
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|origin| !origin.is_empty())
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|list| !list.is_empty())
        .unwrap_or_else(|| {
            let app_url = env
                .get::<String>("APP_URL")
                .unwrap_or_else(|| "http://localhost:8000".to_owned());
            vec![app_url]
        });

    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::only(origins),
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: true,
    }
}
