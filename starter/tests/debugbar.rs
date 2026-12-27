use app::plugins::debugbar::normalize_sql;
use serde_json::Value;
use taoh::Application;
use taoh::db;
use taoh::testing::prelude::*;

async fn n_plus_one_handler() -> taoh::Result<&'static str> {
    for id in 1..=4_i64 {
        let _ = db::query!("SELECT 1 AS v WHERE {id} > 0").select().await?;
    }
    Ok("ok")
}

#[taoh::test]
async fn debugbar_profiles_sql_queries_and_flags_n_plus_one_in_debug_mode() -> taoh::Result<()> {
    let app = Application::configure()
        .with_envs([
            ("APP_DEBUG", "true"),
            ("APP_ENV", "local"),
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
        ])
        .with_plugin(app::plugins::DebugbarPlugin)
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/diag/n-plus-one", n_plus_one_handler);
            });
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(app::plugins::debugbar_profiler);
            });
        })
        .create();

    let res = app.get("/diag/n-plus-one").await;
    res.assert_status(200);
    assert_eq!(res.header("x-taoh-queries"), Some("4"));

    let bar = app.get("/api/_taoh/debugbar").await;
    bar.assert_status(200);
    let payload: Value = bar.json();
    assert_eq!(payload["enabled"], true);

    let first = &payload["requests"][0];
    assert_eq!(first["path"], "/diag/n-plus-one");
    assert_eq!(first["sqlCount"], 4);
    assert_eq!(first["nPlusOne"].as_array().map(Vec::len), Some(1));
    assert_eq!(first["nPlusOne"][0]["count"], 4);

    let cleared = app.delete("/api/_taoh/debugbar").await;
    cleared.assert_status(204);

    let after = app.get("/api/_taoh/debugbar").await;
    let after_payload: Value = after.json();
    assert_eq!(after_payload["requests"].as_array().map(Vec::len), Some(0));

    Ok(())
}

#[taoh::test]
async fn debugbar_is_disabled_when_app_debug_is_false() -> taoh::Result<()> {
    let app = Application::configure()
        .with_envs([
            ("APP_DEBUG", "false"),
            ("APP_ENV", "production"),
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
        ])
        .with_plugin(app::plugins::DebugbarPlugin)
        .create();

    let res = app.get("/api/_taoh/debugbar").await;
    res.assert_status(404);

    assert_eq!(
        normalize_sql("SELECT * FROM users WHERE id = 42 AND email = 'a@b.com'"),
        "SELECT * FROM users WHERE id = ? AND email = ?"
    );

    Ok(())
}
