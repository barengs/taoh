use taoh::db::seeder;
use taoh::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> taoh::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}
