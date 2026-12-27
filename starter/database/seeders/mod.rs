pub mod user_seeder;

use taoh::db::seeder;
use taoh::rbac::{Role, WILDCARD_PERMISSION};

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

    user_seeder::user_seeder().await?;

    Ok(())
}
