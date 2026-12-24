use taoh::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> taoh::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.big_integer("actor_id").nullable();
            table.string("action");
            table.string("subject").nullable();
            table.text("metadata").default("{}");
            table.timestamps();
        })
        .await
}
