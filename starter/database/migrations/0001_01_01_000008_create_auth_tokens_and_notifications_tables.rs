use taoh::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> taoh::Result<()> {
    tx.schema()
        .create("password_reset_tokens", |table| {
            table.id();
            table.string("email").unique();
            table.string("token_hash");
            table.timestamp("expires_at");
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("email_verification_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("token_hash").unique();
            table.timestamp("expires_at");
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("body");
            table.string("action_url").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();
        })
        .await
}
