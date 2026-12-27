use taoh::db::seeder;
use taoh::model::create;
use taoh::rbac::HasRoles;

use crate::models::User;

/// Default test user seeder (`taoh db:seed user_seeder`).
///
/// Seeds deterministic test accounts for local development and QA (idempotent across runs):
/// - `admin@example.com` (`super-admin`, password: `password`)
/// - `manager@example.com` (`admin`, password: `password`)
/// - `test@example.com` (`user`, password: `password`)
/// - Plus 5 generated sample users via `User::factory()` when the table has fewer than 8 users.
#[seeder(without_events)]
pub async fn user_seeder() -> taoh::Result<()> {
    let accounts = [
        ("Admin Taoh", "admin@example.com", "super-admin"),
        ("Manager Taoh", "manager@example.com", "admin"),
        ("Test User", "test@example.com", "user"),
    ];

    for (name, email, role) in accounts {
        let user = match User::query().filter(User::email.eq(email)).first().await? {
            Some(existing) => existing,
            None => {
                create!(User::factory() {
                    name: name,
                    email: email,
                })
                .await?
            }
        };

        user.assign_role(role).await?;
    }

    let current_count = User::query().count().await?;
    if current_count < 8 {
        for _ in current_count..8 {
            let sample = User::factory().create().await?;
            sample.assign_role("user").await?;
        }
    }

    Ok(())
}
