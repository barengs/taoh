use app::models::User;
use app::plugins::audit_log::{diff_values, redact_sensitive_json};
use app::plugins::{AuditEntry, AuditLogPlugin};
use serde_json::{Value, json};
use taoh::rbac::{HasRoles, Role};
use taoh::testing::prelude::*;

#[taoh::test]
async fn audit_trail_records_http_mutations_diffs_and_redacts_secrets(app: Application) -> taoh::Result<()> {
    // 1. Unit verify diff & automatic secret redaction
    let before = json!({
        "name": "Budi",
        "email": "budi@example.com",
        "password": "old-secret-password",
        "api_token": "tok-111"
    });
    let after = json!({
        "name": "Budi Santoso",
        "email": "budi@example.com",
        "password": "new-secret-password",
        "api_token": "tok-222"
    });
    let (old_diff, new_diff) = diff_values(&before, &after);
    assert_eq!(old_diff["name"], json!("Budi"));
    assert_eq!(new_diff["name"], json!("Budi Santoso"));
    assert!(old_diff.get("email").is_none(), "unchanged field should be omitted from diff");
    assert!(old_diff.get("password").is_none(), "both redacted passwords match so omitted");
    assert_eq!(
        redact_sensitive_json(json!({ "password": "abc", "refresh_token": "xyz" })),
        json!({ "password": "[REDACTED]", "refresh_token": "[REDACTED]" })
    );

    // 2. Setup admin with roles.view permission
    let admin_role = Role::create_default("audit-admin").await?;
    admin_role.sync_permissions(&["roles.view", "roles.manage"]).await?;
    let admin = User::factory().create().await?;
    admin.assign_role("audit-admin").await?;

    // 3. Domain audit entry with diff
    AuditLogPlugin::log(
        AuditEntry::new("course.updated")
            .event("updated")
            .actor(admin.id, Some(admin.email.clone()))
            .subject("Course", Some("101".to_owned()))
            .diff(&json!({ "title": "Algoritma" }), &json!({ "title": "Struktur Data" })),
    )
    .await?;

    // 4. Trigger an HTTP mutation (PUT /api/plugins/settings) -> auto-recorded by audit_trail_middleware
    app.put("/api/plugins/settings")
        .acting_as(&admin)
        .header("accept", "application/json")
        .header("x-forwarded-for", "203.0.113.10")
        .header("user-agent", "TaohTestClient/1.0")
        .json(json!({ "key": "site.mode", "value": "production-ready" }))
        .await
        .assert_ok();

    // 5. Query filterable JSON API (backend-only service, no UI)
    let domain_logs: Value = app
        .get("/api/plugins/audit-log?action=course.updated&subject=Course")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(domain_logs.as_array().map(Vec::len), Some(1));
    assert_eq!(domain_logs[0]["event"], "updated");
    assert_eq!(domain_logs[0]["subjectId"], "101");
    assert!(
        domain_logs[0]["newValues"]
            .as_str()
            .is_some_and(|s| s.contains("Struktur Data"))
    );

    let http_logs: Value = app
        .get("/api/plugins/audit-log?event=http.mutation")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    let matched = http_logs
        .as_array()
        .and_then(|rows| rows.iter().find(|r| r["path"] == "/api/plugins/settings"))
        .expect("HTTP mutation audit entry should be recorded automatically");
    assert_eq!(matched["method"], "PUT");
    assert_eq!(matched["statusCode"], 200);
    assert!(matched["ipAddress"].as_str().is_some_and(|ip| !ip.is_empty()));
    assert_eq!(matched["userAgent"], "TaohTestClient/1.0");
    assert_eq!(matched["actorId"], admin.id as i64);

    Ok(())
}
