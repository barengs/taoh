use taoh::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> taoh::Result<()> {
    tx.schema()
        .create("app_settings", |table| {
            table.id();
            table.string("key").unique();
            table.text("value").default("");
            table.timestamps();
        })
        .await
}
