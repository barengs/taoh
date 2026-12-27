use app::models::User;
use app::seeders::database;
use taoh::rbac::HasRoles;
use taoh::testing::prelude::*;

#[taoh::test]
async fn default_database_and_user_seeder_create_idempotent_test_users(app: Application) -> taoh::Result<()> {
    let _ = &app;

    database().await?;
    let first_count = User::query().count().await?;
    assert_eq!(first_count, 8);

    let admin = User::query()
        .filter(User::email.eq("admin@example.com"))
        .first()
        .await?
        .expect("admin test account should exist");
    assert!(admin.has_role("super-admin").await?);
    assert!(admin.has_permission("roles.manage").await?);

    let manager = User::query()
        .filter(User::email.eq("manager@example.com"))
        .first()
        .await?
        .expect("manager test account should exist");
    assert!(manager.has_role("admin").await?);

    // Running again stays idempotent without duplicate email errors.
    database().await?;
    assert_eq!(User::query().count().await?, first_count);

    Ok(())
}
