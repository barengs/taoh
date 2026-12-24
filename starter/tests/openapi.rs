use taoh::testing::prelude::*;

#[taoh::test]
async fn openapi_spec_and_explorer_are_served_in_non_production(app: Application) {
    app.get("/api/openapi.json")
        .await
        .assert_ok()
        .assert_json_path("openapi", "3.1.0");

    let docs = app.get("/api/docs").await;
    docs.assert_ok();
    assert!(docs.text().contains("OpenAPI 3.1.0"));
}
