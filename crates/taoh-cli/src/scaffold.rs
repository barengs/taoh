use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use clap::ValueEnum;

const WORKSPACE_TAOH_CRATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../taoh");
const STARTER_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../starter");

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum DatabaseDriver {
    Postgres,
    Mysql,
    Sqlite,
}

impl DatabaseDriver {
    pub const fn cargo_feature(self) -> &'static str {
        match self {
            Self::Postgres => "database-postgres",
            Self::Mysql => "database-mysql",
            Self::Sqlite => "database-sqlite",
        }
    }

    pub const fn connection_name(self) -> &'static str {
        match self {
            Self::Postgres => "postgres",
            Self::Mysql => "mysql",
            Self::Sqlite => "sqlite",
        }
    }

    pub fn default_url(self, app_name: &str) -> String {
        let db_name = app_name.replace('-', "_").to_ascii_lowercase();
        match self {
            Self::Postgres => format!("postgres://postgres@127.0.0.1/{db_name}"),
            Self::Mysql => format!("mysql://root@127.0.0.1:3306/{db_name}"),
            Self::Sqlite => "sqlite://storage/app/database.sqlite?mode=rwc".to_owned(),
        }
    }
}

pub fn create_project(name: &str, db: DatabaseDriver, taoh_path: Option<PathBuf>) -> io::Result<PathBuf> {
    validate_name(name)?;

    let target = PathBuf::from(name);
    if target.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("directory `{}` already exists", target.display()),
        ));
    }

    let starter = Path::new(STARTER_DIR);
    if !starter.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("starter template directory not found at {}", starter.display()),
        ));
    }

    copy_dir(starter, &target)?;

    let taoh_dep = taoh_path.unwrap_or_else(|| PathBuf::from(WORKSPACE_TAOH_CRATE));
    let taoh_dep = fs::canonicalize(&taoh_dep).unwrap_or(taoh_dep);

    let cargo_path = target.join("Cargo.toml");
    let cargo = fs::read_to_string(&cargo_path)?
        .replace("name = \"taoh-starter\"", &format!("name = \"{name}\""))
        .replace("path = \"../crates/taoh\"", &format!("path = \"{}\"", taoh_dep.display()))
        .replace("\"database-postgres\"", &format!("\"{}\"", db.cargo_feature()));
    fs::write(&cargo_path, cargo)?;

    let db_conn = db.connection_name();
    let db_url = db.default_url(name);

    let db_config_path = target.join("src/config/database.rs");
    if db_config_path.exists() {
        let db_config = format!(
            r#"use taoh::config::database::{{ConnectionConfig, Database}};
use taoh::config::{{self, Env}};

#[config::section]
fn database(env: &Env) -> Database {{
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "{db_conn}",
            ConnectionConfig::new("{db_url}"),
        )
        .apply_env(env);

    database
}}
"#
        );
        fs::write(&db_config_path, db_config)?;
    }

    let env_example_path = target.join(".env.example");
    if env_example_path.exists() {
        let env_example = fs::read_to_string(&env_example_path)?
            .replace("DB_CONNECTION=postgres", &format!("DB_CONNECTION={db_conn}"))
            .replace(
                "DATABASE_URL=postgres://postgres@127.0.0.1/taoh",
                &format!("DATABASE_URL={db_url}"),
            );
        fs::write(&env_example_path, &env_example)?;

        let env_content = env_example.replace("APP_NAME=Taoh", &format!("APP_NAME={name}"));
        fs::write(target.join(".env"), env_content)?;
    }

    Ok(target)
}

pub fn create_plugin(name: &str, standalone_crate: bool, taoh_path: Option<PathBuf>) -> io::Result<String> {
    validate_name(name)?;

    let slug = name.replace('_', "-").to_ascii_lowercase();
    let module_name = slug.replace('-', "_");
    let struct_name = format!("{}Plugin", to_pascal_case(&slug));
    let display_name = to_title_case(&slug);

    if standalone_crate {
        let crate_name = format!("taoh-plugin-{slug}");
        let target = PathBuf::from(&crate_name);
        if target.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("directory `{}` already exists", target.display()),
            ));
        }

        let taoh_dep = taoh_path.unwrap_or_else(|| PathBuf::from(WORKSPACE_TAOH_CRATE));
        let taoh_dep = fs::canonicalize(&taoh_dep).unwrap_or(taoh_dep);

        fs::create_dir_all(target.join("src"))?;
        fs::write(
            target.join("Cargo.toml"),
            format!(
                r#"[package]
name = "{crate_name}"
version = "0.1.0"
edition = "2024"
rust-version = "1.99"

[dependencies]
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
taoh = {{ path = "{}" }}
"#,
                taoh_dep.display()
            ),
        )?;
        fs::write(
            target.join("src/lib.rs"),
            plugin_source(&slug, &display_name, &struct_name),
        )?;

        return Ok(format!(
            "Created standalone plugin crate `{crate_name}` at {}\n\nRegister it in your app's `src/app.rs`:\n  .with_plugin({}::{struct_name})",
            target.display(),
            crate_name.replace('-', "_")
        ));
    }

    let plugins_dir = PathBuf::from("src/plugins");
    fs::create_dir_all(&plugins_dir)?;

    let file_path = plugins_dir.join(format!("{module_name}.rs"));
    if file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("plugin file `{}` already exists", file_path.display()),
        ));
    }

    fs::write(&file_path, plugin_source(&slug, &display_name, &struct_name))?;

    let mod_file = plugins_dir.join("mod.rs");
    let mod_entry = format!("pub mod {module_name};\npub use {module_name}::{struct_name};\n");
    if mod_file.exists() {
        let mut existing = fs::read_to_string(&mod_file)?;
        if !existing.contains(&format!("mod {module_name};")) {
            if !existing.ends_with('\n') && !existing.is_empty() {
                existing.push('\n');
            }
            existing.push_str(&mod_entry);
            fs::write(&mod_file, existing)?;
        }
    } else {
        fs::write(&mod_file, mod_entry)?;
    }

    Ok(format!(
        "Created plugin `{struct_name}` at {}\n\nNext steps:\n  1. Ensure `pub mod plugins;` is declared in `src/lib.rs`\n  2. Register `.with_plugin(crate::plugins::{struct_name})` in `src/app.rs`\n  3. Verify with `taoh plugins:list` and `GET /api/plugins/{slug}`",
        file_path.display()
    ))
}

fn plugin_source(slug: &str, display_name: &str, struct_name: &str) -> String {
    format!(
        r#"use serde_json::json;
use taoh::config::{{Config, Env}};
use taoh::container::{{Container, Registrar}};
use taoh::plugin::{{Plugin, PluginMeta}};
use taoh::prelude::*;

pub struct {struct_name};

impl Plugin for {struct_name} {{
    fn meta(&self) -> PluginMeta {{
        PluginMeta {{
            id: "{slug}",
            name: "{display_name}",
            version: "0.1.0",
            description: "Custom Taoh plugin for {display_name}.",
        }}
    }}

    fn config(&self, _config: &mut Config, _env: &Env) {{}}

    fn register(&self, app: &mut Registrar) {{
        app.routing().api(|route| {{
            route.get("/plugins/{slug}", async || {{
                Json(json!({{
                    "plugin": "{slug}",
                    "status": "ok",
                }}))
            }});
        }});
    }}

    async fn boot(&self, _app: &Container) -> taoh::Result<()> {{
        Ok(())
    }}
}}
"#
    )
}

fn validate_name(name: &str) -> io::Result<()> {
    if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "name must contain only letters, digits, `-`, or `_`",
        ));
    }
    Ok(())
}

fn to_pascal_case(slug: &str) -> String {
    slug.split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn to_title_case(slug: &str) -> String {
    slug.split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn copy_dir(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if matches!(name.as_ref(), "node_modules" | "target" | ".git") {
            continue;
        }

        let src_path = entry.path();
        let dst_path = dst.join(&file_name);

        if entry.file_type()?.is_dir() {
            copy_dir(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}
