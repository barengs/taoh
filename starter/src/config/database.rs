use taoh::config::database::{ConnectionConfig, Database};
use taoh::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/taoh"),
        )
        .apply_env(env);

    database
}
