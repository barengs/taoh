use app::models::User;
use taoh::rbac::{HasRoles, Role};
use taoh::testing::prelude::*;

#[taoh::test]
async fn realtime_snapshot_and_admin_monitor_enforce_auth_and_permissions(app: Application) -> taoh::Result<()> {
    let regular = User::factory().create().await?;

    app.get("/api/realtime/snapshot")
        .acting_as(&regular)
        .await
        .assert_ok()
        .assert_json_path("userId", regular.id);

    app.get("/api/admin/monitor")
        .acting_as(&regular)
        .await
        .assert_forbidden();

    let admin_role = Role::create_default("ops-admin").await?;
    admin_role.give_permission("roles.view").await?;
    let admin = User::factory().create().await?;
    admin.assign_role("ops-admin").await?;

    app.get("/api/admin/monitor")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("databaseOk", true);

    app.get("/api/uploads")
        .acting_as(&regular)
        .await
        .assert_ok();

    Ok(())
}
