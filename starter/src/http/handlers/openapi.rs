use serde_json::{Value, json};
use taoh::http::header::{HeaderName, HeaderValue};
use taoh::prelude::*;

/// Returns the OpenAPI 3.1 specification for built-in Taoh application routes.
pub async fn spec() -> Response {
    let config = taoh::config();
    if config.app.env.is_production() && std::env::var("OPENAPI_ENABLED").as_deref() != Ok("true") {
        return StatusCode::NOT_FOUND.into_response();
    }

    Json(build_openapi_spec(&config.app.name, &config.app.url)).into_response()
}

/// Interactive lightweight API explorer backed by `/api/openapi.json`.
pub async fn docs() -> Response {
    let config = taoh::config();
    if config.app.env.is_production() && std::env::var("OPENAPI_ENABLED").as_deref() != Ok("true") {
        return StatusCode::NOT_FOUND.into_response();
    }

    let nonce_attr = taoh::view::csp_nonce()
        .map(|n| format!(r#" nonce="{n}""#))
        .unwrap_or_default();
    let app_name = &config.app.name;

    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>{app_name} — OpenAPI 3.1 Explorer</title>
    <link rel="icon" type="image/x-icon" href="/favicon.ico">
    <style>
        body {{ font-family: system-ui, -apple-system, sans-serif; margin: 0; background: #fdfdfc; color: #1b1b18; }}
        .stripe {{ height: 4px; background: repeating-linear-gradient(90deg, #dc2626 0 24px, #fff 24px 48px); }}
        main {{ max-width: 960px; margin: 0 auto; padding: 2rem 1.5rem; }}
        h1 {{ margin: 0 0 0.25rem; font-size: 1.75rem; }}
        .meta {{ color: #686762; font-size: 0.9rem; margin-bottom: 1.5rem; }}
        .card {{ border: 1px solid #e5e5e2; border-radius: 8px; background: #fff; margin-bottom: 0.75rem; padding: 0.9rem 1rem; }}
        .method {{ display: inline-block; font-family: ui-monospace, monospace; font-size: 11px; font-weight: 700; padding: 2px 8px; border-radius: 4px; margin-right: 0.6rem; color: #fff; background: #dc2626; }}
        .method.GET {{ background: #15803d; }}
        .method.POST {{ background: #dc2626; }}
        .method.PUT, .method.PATCH {{ background: #b45309; }}
        .method.DELETE {{ background: #991b1b; }}
        .path {{ font-family: ui-monospace, monospace; font-weight: 600; font-size: 0.95rem; }}
        .desc {{ margin: 0.35rem 0 0; color: #686762; font-size: 0.875rem; }}
        a {{ color: #dc2626; }}
    </style>
</head>
<body>
    <div class="stripe"></div>
    <main>
        <h1>{app_name} API Reference</h1>
        <p class="meta">OpenAPI 3.1.0 · Raw spec: <a href="/api/openapi.json">/api/openapi.json</a></p>
        <div id="endpoints">Loading specification...</div>
    </main>
    <script{nonce_attr}>
        fetch('/api/openapi.json')
            .then((r) => r.json())
            .then((doc) => {{
                const host = document.getElementById('endpoints');
                const entries = [];
                for (const [path, methods] of Object.entries(doc.paths || {{}})) {{
                    for (const [method, info] of Object.entries(methods)) {{
                        const upper = method.toUpperCase();
                        entries.push(
                            '<div class="card"><span class="method ' + upper + '">' + upper + '</span>' +
                            '<span class="path">' + path + '</span>' +
                            '<p class="desc">' + (info.summary || '') + '</p></div>'
                        );
                    }}
                }}
                host.innerHTML = entries.join('');
            }})
            .catch(() => {{
                document.getElementById('endpoints').textContent = 'Failed to load /api/openapi.json';
            }});
    </script>
</body>
</html>"#
    );

    (
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("text/html; charset=utf-8"),
        )],
        html,
    )
        .into_response()
}

pub fn build_openapi_spec(app_name: &str, app_url: &str) -> Value {
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": format!("{app_name} API"),
            "version": taoh::VERSION,
            "description": "Taoh full-stack application OpenAPI 3.1 specification."
        },
        "servers": [{ "url": app_url }],
        "paths": {
            "/up": {
                "get": { "tags": ["System"], "summary": "Application health check", "responses": { "200": { "description": "Healthy" } } }
            },
            "/api/bootstrap": {
                "get": { "tags": ["System"], "summary": "Bootstrap metadata for the React + Redux SPA", "responses": { "200": { "description": "App bootstrap payload" } } }
            },
            "/api/version": {
                "get": { "tags": ["System"], "summary": "Framework version info", "responses": { "200": { "description": "Version JSON" } } }
            },
            "/api/plugins/system-info": {
                "get": { "tags": ["Plugins"], "summary": "SystemInfoPlugin runtime metadata", "responses": { "200": { "description": "Plugin list and runtime metadata" } } }
            },
            "/api/auth/me": {
                "get": { "tags": ["Auth"], "summary": "Return currently authenticated user, roles, and permissions", "responses": { "200": { "description": "Session payload" } } }
            },
            "/api/auth/register": {
                "post": {
                    "tags": ["Auth"],
                    "summary": "Register a new user and start an authenticated session",
                    "responses": {
                        "201": { "description": "User registered" },
                        "422": { "description": "Validation errors" }
                    }
                }
            },
            "/api/auth/login": {
                "post": {
                    "tags": ["Auth"],
                    "summary": "Authenticate with email and password (throttled 5/min)",
                    "responses": {
                        "200": { "description": "Authenticated session" },
                        "422": { "description": "Invalid credentials or validation errors" }
                    }
                }
            },
            "/api/auth/logout": {
                "post": { "tags": ["Auth"], "summary": "Invalidate session and rotate CSRF token", "responses": { "200": { "description": "Logged out" } } }
            },
            "/api/rbac/me": {
                "get": { "tags": ["RBAC"], "summary": "Authenticated user's roles and permissions", "responses": { "200": { "description": "User access payload" }, "401": { "description": "Unauthenticated" } } }
            },
            "/api/rbac/roles": {
                "get": { "tags": ["RBAC"], "summary": "List all roles with permissions (requires roles.view)", "responses": { "200": { "description": "Roles list" }, "403": { "description": "Forbidden" } } },
                "post": { "tags": ["RBAC"], "summary": "Create or update a role (requires roles.manage)", "responses": { "201": { "description": "Role saved" }, "403": { "description": "Forbidden" } } }
            },
            "/api/rbac/permissions": {
                "get": { "tags": ["RBAC"], "summary": "List all permissions (requires roles.view)", "responses": { "200": { "description": "Permissions list" } } },
                "post": { "tags": ["RBAC"], "summary": "Create a permission (requires roles.manage)", "responses": { "201": { "description": "Permission saved" } } }
            },
            "/api/rbac/users/{user}/roles": {
                "post": { "tags": ["RBAC"], "summary": "Sync roles assigned to a user (requires users.assign_roles)", "responses": { "200": { "description": "Updated user roles" } } }
            }
        }
    })
}
