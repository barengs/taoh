use taoh::db::seeder;
use taoh::model::create;
use taoh::rbac::{HasRoles, Role, WILDCARD_PERMISSION};

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> taoh::Result<()> {
    let super_admin = Role::create_default("super-admin").await?;
    super_admin.sync_permissions(&[WILDCARD_PERMISSION]).await?;

    let admin = Role::create_default("admin").await?;
    admin
        .sync_permissions(&[
            "roles.view",
            "roles.manage",
            "users.view",
            "users.manage",
            "users.assign_roles",
        ])
        .await?;

    Role::create_default("user").await?;

    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    user.assign_role("super-admin").await?;

    Ok(())
}
