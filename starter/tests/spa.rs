use taoh::testing::prelude::*;

#[taoh::test]
async fn the_spa_shell_renders_at_root(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_view_is("app")
        .assert_view_has("bootstrap.taohVersion", taoh::VERSION)
        .assert_see("window.__APP_BOOTSTRAP__");
}

#[taoh::test]
async fn unknown_web_routes_serve_the_spa_fallback(app: Application) {
    app.get("/dashboard").await.assert_ok().assert_view_is("app");
}

#[taoh::test]
async fn the_health_endpoint_responds_ok(app: Application) {
    app.get("/up").await.assert_ok();
}
