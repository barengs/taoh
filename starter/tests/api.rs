use taoh::testing::prelude::*;

#[taoh::test]
async fn the_api_reports_taoh_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "taoh": taoh::VERSION }));
}

#[taoh::test]
async fn the_api_returns_bootstrap_payload(app: Application) {
    app.get("/api/bootstrap")
        .await
        .assert_ok()
        .assert_json_path("taohVersion", taoh::VERSION)
        .assert_json_path("environment", "testing");
}

#[taoh::test]
async fn unknown_api_routes_return_not_found(app: Application) {
    app.get("/api/does-not-exist").await.assert_not_found();
}
