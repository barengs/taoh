use std::fs;
use std::io;
use std::path::PathBuf;

use clap::ValueEnum;

include!(concat!(env!("OUT_DIR"), "/embedded_starter.rs"));

const DEFAULT_GIT_REPO: &str = "https://github.com/barengs/taoh.git";
const DEFAULT_GIT_BRANCH: &str = "main";

#[derive(Clone, Debug)]
pub enum TaohSource {
    LocalPath(PathBuf),
    GitTag(String),
    GitBranch(String),
}

impl TaohSource {
    pub fn from_args(taoh_path: Option<PathBuf>, taoh_tag: Option<String>) -> Self {
        if let Some(path) = taoh_path {
            let resolved = fs::canonicalize(&path).unwrap_or(path);
            return Self::LocalPath(resolved);
        }

        if let Some(tag) = taoh_tag {
            return Self::GitTag(tag);
        }

        Self::GitBranch(DEFAULT_GIT_BRANCH.to_owned())
    }

    pub fn cargo_dep_spec(&self) -> String {
        match self {
            Self::LocalPath(path) => format!("path = \"{}\"", path.display()),
            Self::GitTag(tag) => format!("git = \"{DEFAULT_GIT_REPO}\", tag = \"{tag}\""),
            Self::GitBranch(branch) => format!("git = \"{DEFAULT_GIT_REPO}\", branch = \"{branch}\""),
        }
    }
}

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

    pub fn env_block(self, app_name: &str) -> String {
        let db_name = app_name.replace('-', "_").to_ascii_lowercase();
        match self {
            Self::Postgres => format!(
                "DB_CONNECTION=postgres\nDB_HOST=127.0.0.1\nDB_PORT=5432\nDB_DATABASE={db_name}\nDB_USERNAME=postgres\nDB_PASSWORD=\n# DATABASE_URL="
            ),
            Self::Mysql => format!(
                "DB_CONNECTION=mysql\nDB_HOST=127.0.0.1\nDB_PORT=3306\nDB_DATABASE={db_name}\nDB_USERNAME=root\nDB_PASSWORD=\n# DATABASE_URL="
            ),
            Self::Sqlite => "DB_CONNECTION=sqlite\n# DB_HOST=127.0.0.1\n# DB_PORT=5432\nDB_DATABASE=storage/app/database.sqlite\n# DB_USERNAME=\n# DB_PASSWORD=\n# DATABASE_URL=".to_owned(),
        }
    }

    pub fn config_source(self, app_name: &str) -> String {
        let db_name = app_name.replace('-', "_").to_ascii_lowercase();
        match self {
            Self::Postgres => format!(
                r#"use taoh::config::database::{{ConnectionConfig, Database, PostgresOptions}};
use taoh::config::{{self, Env}};

#[config::section]
fn database(env: &Env) -> Database {{
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::postgres(
                PostgresOptions::new()
                    .host("127.0.0.1")
                    .port(5432)
                    .database("{db_name}")
                    .username("postgres"),
            ),
        )
        .apply_env(env);

    database
}}
"#
            ),
            Self::Mysql => format!(
                r#"use taoh::config::database::{{ConnectionConfig, Database, MySqlOptions}};
use taoh::config::{{self, Env}};

#[config::section]
fn database(env: &Env) -> Database {{
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "mysql",
            ConnectionConfig::mysql(
                MySqlOptions::new()
                    .host("127.0.0.1")
                    .port(3306)
                    .database("{db_name}")
                    .username("root"),
            ),
        )
        .apply_env(env);

    database
}}
"#
            ),
            Self::Sqlite => r#"use taoh::config::database::{ConnectionConfig, Database, SqliteOptions};
use taoh::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "sqlite",
            ConnectionConfig::sqlite(
                SqliteOptions::new()
                    .filename("storage/app/database.sqlite")
                    .create_if_missing(true),
            ),
        )
        .apply_env(env);

    database
}
"#
            .to_owned(),
        }
    }
}

pub fn create_project(name: &str, db: DatabaseDriver, minimal: bool, source: &TaohSource) -> io::Result<PathBuf> {
    validate_name(name)?;

    let target = PathBuf::from(name);
    if target.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("directory `{}` already exists", target.display()),
        ));
    }

    fs::create_dir_all(&target)?;

    for (rel_path, bytes) in EMBEDDED_STARTER {
        if minimal && is_optional_fullstack_file(rel_path) {
            continue;
        }
        let dst = target.join(rel_path);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dst, bytes)?;
    }

    if minimal {
        apply_minimal_preset(&target)?;
    }

    let cargo_path = target.join("Cargo.toml");
    let cargo = fs::read_to_string(&cargo_path)?
        .replace("name = \"taoh-starter\"", &format!("name = \"{name}\""))
        .replace("path = \"../crates/taoh\"", &source.cargo_dep_spec())
        .replace("\"database-postgres\"", &format!("\"{}\"", db.cargo_feature()));
    fs::write(&cargo_path, cargo)?;

    let db_config_path = target.join("src/config/database.rs");
    if db_config_path.exists() {
        fs::write(&db_config_path, db.config_source(name))?;
    }

    let env_example_path = target.join(".env.example");
    if env_example_path.exists() {
        let default_block = "DB_CONNECTION=postgres\nDB_HOST=127.0.0.1\nDB_PORT=5432\nDB_DATABASE=taoh\nDB_USERNAME=postgres\nDB_PASSWORD=\n# DATABASE_URL=";
        let env_example = fs::read_to_string(&env_example_path)?.replace(default_block, &db.env_block(name));
        fs::write(&env_example_path, &env_example)?;

        let env_content = env_example.replace("APP_NAME=Taoh", &format!("APP_NAME={name}"));
        fs::write(target.join(".env"), env_content)?;
    }

    Ok(target)
}

pub fn create_plugin(name: &str, standalone_crate: bool, source: &TaohSource) -> io::Result<String> {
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
taoh = {{ {} }}
"#,
                source.cargo_dep_spec()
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

pub fn scaffold_rbac() -> io::Result<String> {
    let files = [
        "database/migrations/0001_01_01_000004_create_rbac_tables.rs",
        "src/http/middleware/rbac.rs",
        "src/http/handlers/rbac.rs",
        "resources/js/store/slices/rbacSlice.ts",
        "resources/js/components/Can.tsx",
        "tests/rbac.rs",
    ];

    let mut created = Vec::new();
    let mut skipped = Vec::new();

    for rel in files {
        let Some((_, bytes)) = EMBEDDED_STARTER.iter().find(|(path, _)| *path == rel) else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("embedded template file `{rel}` not found"),
            ));
        };

        let dst = PathBuf::from(rel);
        if dst.exists() {
            skipped.push(rel);
            continue;
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dst, bytes)?;
        created.push(rel);
    }

    let mut out = String::from("RBAC scaffold summary:\n");
    for rel in &created {
        out.push_str(&format!("  + created {rel}\n"));
    }
    for rel in &skipped {
        out.push_str(&format!("  = skipped {rel} (already exists)\n"));
    }
    out.push_str(
        "\nNext steps:\n  1. Implement `taoh::rbac::HasRoles` on your `User` model\n  2. Export `pub mod rbac;` in `src/http/middleware/mod.rs` and `src/http/handlers/mod.rs`\n  3. Register `/api/rbac/*` routes in `src/routes/web.rs` and `rbacReducer` in `resources/js/store/index.ts`\n  4. Run `taoh migrate` and `taoh rbac:list`",
    );
    Ok(out)
}

fn is_optional_fullstack_file(rel: &str) -> bool {
    matches!(
        rel,
        "resources/js/pages/auth/Login.tsx"
            | "resources/js/pages/auth/Register.tsx"
            | "resources/js/pages/auth/ForgotPassword.tsx"
            | "resources/js/pages/auth/ResetPassword.tsx"
            | "resources/js/pages/auth/VerifyEmail.tsx"
            | "resources/js/pages/Dashboard.tsx"
            | "resources/js/pages/settings/Profile.tsx"
            | "resources/js/pages/admin/Rbac.tsx"
            | "resources/js/pages/admin/Monitor.tsx"
    )
}

fn apply_minimal_preset(target: &std::path::Path) -> io::Result<()> {
    let app_shell = target.join("resources/js/components/AppShell.tsx");
    if app_shell.exists() {
        fs::write(
            &app_shell,
            r#"import { useEffect } from 'react';

import { DevDebugbar } from '@/components/DevDebugbar';
import { DevErrorOverlay } from '@/components/DevErrorOverlay';
import { ToastContainer } from '@/components/ui/ToastContainer';
import { I18nProvider } from '@/i18n';
import ErrorPage from '@/pages/Error';
import Welcome from '@/pages/Welcome';
import { matchPluginRoute } from '@/plugins';
import { RouterProvider, useNavigate } from '@/router';
import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { fetchAppBootstrap } from '@/store/slices/appSlice';

function RoutedViews() {
    const dispatch = useAppDispatch();
    const navigate = useNavigate();
    const { name, taohVersion, currentPath } = useAppSelector((state) => state.app);

    useEffect(() => {
        if (!taohVersion) {
            void dispatch(fetchAppBootstrap());
        }
    }, [dispatch, taohVersion]);

    const pluginRoute = matchPluginRoute(currentPath);

    useEffect(() => {
        document.title = currentPath === '/' ? name : pluginRoute ? `${pluginRoute.title} · ${name}` : `404 · ${name}`;
    }, [currentPath, name, pluginRoute]);

    if (currentPath === '/') {
        return <Welcome />;
    }

    if (pluginRoute) {
        const PluginComponent = pluginRoute.component;
        return <PluginComponent onNavigate={navigate} />;
    }

    return <ErrorPage error={{ status: 404, message: 'Not Found' }} onNavigateHome={() => navigate('/')} />;
}

export default function AppShell() {
    return (
        <I18nProvider>
            <RouterProvider>
                <RoutedViews />
                <ToastContainer />
                {import.meta.env.DEV && <DevDebugbar />}
                {import.meta.env.DEV && <DevErrorOverlay />}
            </RouterProvider>
        </I18nProvider>
    );
}
"#,
        )?;
    }

    Ok(())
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
