use taoh::config::database::{ConnectionConfig, Database, PostgresOptions};
use taoh::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::postgres(
                PostgresOptions::new()
                    .host("127.0.0.1")
                    .port(5432)
                    .database("taoh")
                    .username("postgres"),
            ),
        )
        .apply_env(env);

    database
}
