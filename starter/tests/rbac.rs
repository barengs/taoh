use app::models::User;
use taoh::rbac::{HasRoles, Role, WILDCARD_PERMISSION};
use taoh::testing::prelude::*;

#[taoh::test]
async fn users_inherit_permissions_from_roles_and_direct_grants(app: Application) -> taoh::Result<()> {
    let _ = &app;
    let editor = Role::create_default("editor").await?;
    editor.give_permissions(&["posts.view", "posts.edit"]).await?;

    let user = User::factory().create().await?;
    user.assign_role("editor").await?;
    user.give_permission("posts.publish").await?;

    assert!(user.has_role("editor").await?);
    assert!(!user.has_role("admin").await?);
    assert!(user.has_any_role(&["admin", "editor"]).await?);
    assert!(user.has_permission("posts.edit").await?);
    assert!(user.has_permission("posts.publish").await?);
    assert!(!user.has_permission("posts.delete").await?);
    assert!(user.has_direct_permission("posts.publish").await?);
    assert!(!user.has_direct_permission("posts.edit").await?);

    user.remove_role("editor").await?;
    assert!(!user.has_permission("posts.edit").await?);
    assert!(user.has_permission("posts.publish").await?);

    Ok(())
}

#[taoh::test]
async fn wildcard_permission_grants_super_admin_access(app: Application) -> taoh::Result<()> {
    let _ = &app;
    let super_admin = Role::create_default("super-admin").await?;
    super_admin.give_permission(WILDCARD_PERMISSION).await?;

    let user = User::factory().create().await?;
    user.assign_role("super-admin").await?;

    assert!(user.has_permission("anything.at.all").await?);
    assert!(user.has_all_permissions(&["roles.manage", "users.manage"]).await?);

    Ok(())
}

#[taoh::test]
async fn rbac_endpoints_enforce_authentication_and_permissions(app: Application) -> taoh::Result<()> {
    let guest_res = app.get("/api/rbac/me").header("accept", "application/json").await;
    guest_res.assert_unauthorized();

    let regular = User::factory().create().await?;
    app.get("/api/rbac/roles").acting_as(&regular).await.assert_forbidden();

    let manager_role = Role::create_default("role-manager").await?;
    manager_role
        .sync_permissions(&["roles.view", "roles.manage", "users.assign_roles"])
        .await?;

    let admin = User::factory().create().await?;
    admin.assign_role("role-manager").await?;

    app.get("/api/rbac/me")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("roles.0", "role-manager");

    app.post("/api/rbac/roles")
        .acting_as(&admin)
        .json(json!({
            "name": "teacher",
            "permissions": ["classes.view", "grades.edit"]
        }))
        .await
        .assert_created()
        .assert_json_path("name", "teacher");

    app.get("/api/rbac/roles")
        .acting_as(&admin)
        .await
        .assert_ok();

    app.post(format!("/api/rbac/users/{}/roles", regular.id))
        .acting_as(&admin)
        .json(json!({ "roles": ["teacher"] }))
        .await
        .assert_ok()
        .assert_json_path("roles.0", "teacher");

    assert!(regular.has_permission("grades.edit").await?);

    Ok(())
}
