use taoh::testing::prelude::*;

#[taoh::test]
async fn web_responses_include_security_headers_and_csp_nonce(app: Application) {
    let response = app.get("/").await;

    response
        .assert_ok()
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("x-frame-options", "DENY")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin");

    let csp = response
        .header("content-security-policy")
        .expect("Content-Security-Policy header should be present");
    assert!(csp.contains("script-src 'self' 'nonce-"), "unexpected CSP: {csp}");
}
