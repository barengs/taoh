use taoh::http::header::{HeaderName, HeaderValue};
use taoh::http::{Next, middleware};
use taoh::prelude::*;

/// Attaches standard security response headers and a per-request CSP nonce.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let nonce = taoh::str::random(24);
    taoh::view::use_csp_nonce(&nonce);

    let mut response = next.run(request).await;
    let is_production = taoh::config().app.env.is_production();

    let csp = if is_production {
        format!(
            "default-src 'self'; script-src 'self' 'nonce-{nonce}'; style-src 'self' 'unsafe-inline' https://fonts.bunny.net; font-src 'self' https://fonts.bunny.net data:; img-src 'self' data: https:; connect-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'"
        )
    } else {
        format!(
            "default-src 'self'; script-src 'self' 'nonce-{nonce}' http://localhost:* http://127.0.0.1:*; style-src 'self' 'unsafe-inline' https://fonts.bunny.net http://localhost:* http://127.0.0.1:*; font-src 'self' https://fonts.bunny.net data:; img-src 'self' data: blob: https: http://localhost:* http://127.0.0.1:*; connect-src 'self' ws://localhost:* ws://127.0.0.1:* http://localhost:* http://127.0.0.1:*; object-src 'none'; base-uri 'self'; frame-ancestors 'none'"
        )
    };

    let headers = response.headers_mut();
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    if let Ok(value) = HeaderValue::from_str(&csp) {
        headers.insert(HeaderName::from_static("content-security-policy"), value);
    }
    if is_production {
        headers.insert(
            HeaderName::from_static("strict-transport-security"),
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }

    response
}
