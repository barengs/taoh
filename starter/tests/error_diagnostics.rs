use serde_json::Value;
use taoh::Application;
use taoh::config::Env;
use taoh::db;
use taoh::testing::prelude::*;

async fn failing_sql_handler() -> taoh::Result<&'static str> {
    let _ = db::query!("SELECT id FROM table_yang_tidak_ada_diag")
        .select()
        .await?;
    Ok("ok")
}

#[taoh::test]
async fn sql_error_returns_rich_debug_json_and_html_when_app_debug_is_true() -> taoh::Result<()> {
    let app = Application::configure()
        .with_envs([
            ("APP_DEBUG", "true"),
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
        ])
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/diag/sql-fail", failing_sql_handler);
            });
        })
        .create();

    // 1. JSON API request gets SQL diagnostics, hint, and exact source lines.
    let json_res = app
        .get("/diag/sql-fail")
        .header("accept", "application/json")
        .await;
    json_res.assert_status(500);

    let payload: Value = json_res.json();
    assert_eq!(payload["status"], 500);
    assert!(
        payload["sql"]["sql"]
            .as_str()
            .is_some_and(|s| s.contains("SELECT id FROM table_yang_tidak_ada_diag")),
        "expected sql query in debug JSON payload, got: {payload}"
    );
    assert!(
        payload["sql"]["hint"].as_str().is_some_and(|h| h.contains("taoh migrate")),
        "expected actionable SQL hint in debug JSON payload, got: {payload}"
    );
    assert!(
        payload["source"]["lines"]
            .as_array()
            .is_some_and(|lines| lines.iter().any(|l| l["current"] == true)),
        "expected highlighted source snippet in debug JSON payload, got: {payload}"
    );

    // 2. Browser HTML request gets SQL panel, source snippet, and Copy Error button.
    let html_res = app
        .get("/diag/sql-fail")
        .header("accept", "text/html")
        .await;
    html_res.assert_status(500);
    let html = html_res.text();
    assert!(html.contains("SQL &amp; Database Error"));
    assert!(html.contains("SELECT id FROM table_yang_tidak_ada_diag"));
    assert!(html.contains("Saran Perbaikan:"));
    assert!(html.contains(r#"aria-current="true""#));
    assert!(html.contains("taoh-copy-error"));

    Ok(())
}

#[taoh::test]
async fn sql_error_redacts_internal_details_when_app_debug_is_false() -> taoh::Result<()> {
    let app = Application::configure()
        .with_envs([
            ("APP_DEBUG", "false"),
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
        ])
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/diag/sql-fail", failing_sql_handler);
            });
        })
        .create();

    let json_res = app
        .get("/diag/sql-fail")
        .header("accept", "application/json")
        .await;
    json_res.assert_status(500);

    let payload: Value = json_res.json();
    assert_eq!(payload["message"], "Server Error");
    assert!(payload.get("sql").is_none());
    assert!(payload.get("source").is_none());
    assert!(payload.get("frames").is_none());

    // Keep Env imported cleanly for future env overrides.
    let _ = Env::default();

    Ok(())
}
