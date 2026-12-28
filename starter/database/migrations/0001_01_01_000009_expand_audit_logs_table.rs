use taoh::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> taoh::Result<()> {
    tx.schema()
        .alter("audit_logs", |table| {
            table.string("actor_type").default("System");
            table.string("actor_email").nullable();
            table.string("event").default("custom");
            table.string("subject_id").nullable();
            table.string("method").nullable();
            table.string("path").nullable();
            table.integer("status_code").nullable();
            table.string("ip_address").nullable();
            table.string("user_agent").nullable();
            table.text("old_values").nullable();
            table.text("new_values").nullable();
            table.integer("duration_ms").nullable();
        })
        .await
}
