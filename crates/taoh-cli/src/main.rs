mod doctor;
mod generators;
mod scaffold;
mod typegen;
mod upgrade;

use std::env;
use std::ffi::OsString;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

use clap::{Args, Parser, Subcommand};

use crate::scaffold::{DatabaseDriver, TaohSource};
use crate::upgrade::{FixOptions, UpgradeOptions};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const TAOH_LOGO: &str = r#"  ████████╗  █████╗   ██████╗  ██╗  ██╗
  ╚══██╔══╝ ██╔══██╗ ██╔═══██╗ ██║  ██║
     ██║    ███████║ ██║   ██║ ███████║
     ██║    ██╔══██║ ██║   ██║ ██╔══██║
     ██║    ██║  ██║ ╚██████╔╝ ██║  ██║
     ╚═╝    ╚═╝  ╚═╝  ╚═════╝  ╚═╝  ╚═╝"#;

#[derive(Parser)]
#[command(
    name = "taoh",
    version = VERSION,
    about = "Taoh — Full-stack Rust web framework (React + Redux + TypeScript + Tailwind v4 + Vite Plus)",
    allow_external_subcommands = true,
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Taoh full-stack application (React + Redux + TypeScript + Tailwind CSS v4 + Vite Plus)
    New {
        /// Name of the application directory and Cargo package
        name: String,
        /// Database driver to pre-configure (`postgres`, `mysql`, or `sqlite`)
        #[arg(long, value_enum, default_value_t = DatabaseDriver::Postgres)]
        db: DatabaseDriver,
        /// Scaffold a minimal SPA starter (landing page only, without Auth/RBAC/Monitor UI pages)
        #[arg(long)]
        minimal: bool,
        /// Use a local `crates/taoh` path instead of the GitHub repository (for framework contributors)
        #[arg(long)]
        taoh_path: Option<PathBuf>,
        /// Pin the `taoh` dependency to a specific Git tag (e.g. `v0.2.1`)
        #[arg(long)]
        taoh_tag: Option<String>,
    },
    /// Scaffold built-in RBAC (migration, middleware, REST API, Redux slice, and tests) in an existing Taoh app
    #[command(name = "make:rbac")]
    MakeRbac,
    /// Scaffold JWT authentication service, middleware, API handlers, and frontend client
    #[command(name = "make:auth")]
    MakeAuth {
        /// Generate stateless HS256 JWT authentication scaffolding (default)
        #[arg(long, default_value_t = true)]
        jwt: bool,
        /// Overwrite existing scaffolded JWT auth files if they already exist
        #[arg(long)]
        force: bool,
    },
    /// Generate a full-stack CRUD resource (model, migration, factory, policy, handler, Redux slice, and React page)
    #[command(name = "make:crud")]
    MakeCrud {
        /// Resource name in singular PascalCase or snake_case (e.g. `Course` or `Article`)
        name: String,
    },
    /// Generate a new domain model (`src/models/<name>.rs`) with optional migration, factory, policy, and seeder
    #[command(name = "make:model")]
    MakeModel {
        /// Model name (e.g. `Course` or `CourseCategory`)
        name: String,
        /// Also generate a matching database migration
        #[arg(short = 'm', long = "migration")]
        migration: bool,
        /// Include a `#[factory]` definition in the model file
        #[arg(short = 'f', long = "factory")]
        factory: bool,
        /// Include a `#[policy]` definition in the model file
        #[arg(short = 'p', long = "policy")]
        policy: bool,
        /// Also generate a matching database seeder
        #[arg(short = 's', long = "seeder")]
        seeder: bool,
    },
    /// Generate a new database seeder (`database/seeders/<name>.rs`) for test/initial data
    #[command(name = "make:seeder")]
    MakeSeeder {
        /// Seeder name (e.g. `UserSeeder` or `CourseSeeder`)
        name: String,
    },
    /// Generate a new timestamped database migration (`database/migrations/<timestamp>_<name>.rs`)
    #[command(name = "make:migration")]
    MakeMigration {
        /// Migration name (e.g. `create_courses_table`)
        name: String,
    },
    /// Generate a new CRUD resource handler (`src/http/handlers/<name>.rs`)
    #[command(name = "make:handler")]
    MakeHandler {
        /// Resource handler name (e.g. `courses`)
        name: String,
    },
    /// Generate a new HTTP middleware (`src/http/middleware/<name>.rs`)
    #[command(name = "make:middleware")]
    MakeMiddleware {
        /// Middleware name (e.g. `audit_request`)
        name: String,
    },
    /// Generate a new queued background job (`src/jobs/<name>.rs`)
    #[command(name = "make:job")]
    MakeJob {
        /// Job struct name (e.g. `SendWelcomeEmail`)
        name: String,
    },
    /// Generate a new application console command (`src/console/<name>.rs`)
    #[command(name = "make:command")]
    MakeCommand {
        /// Command name (e.g. `SyncReports`)
        name: String,
    },
    /// Generate a model-connected CSV export service (`src/exports/<name>.rs`)
    #[command(name = "make:export")]
    MakeExport {
        /// Export service name (e.g. `UsersExport` or `CoursesExport`)
        name: String,
        /// Model struct name to bind this export to (e.g. `User` or `Course`)
        #[arg(short = 'm', long = "model")]
        model: Option<String>,
    },
    /// Generate a model-connected CSV import service with row validation (`src/imports/<name>.rs`)
    #[command(name = "make:import")]
    MakeImport {
        /// Import service name (e.g. `UsersImport` or `CoursesImport`)
        name: String,
        /// Model struct name to bind this import to (e.g. `User` or `Course`)
        #[arg(short = 'm', long = "model")]
        model: Option<String>,
    },
    /// Generate a new Taoh plugin (`src/plugins/<name>.rs` or a standalone crate with `--crate`)
    #[command(name = "make:plugin")]
    MakePlugin {
        /// Plugin identifier (e.g. `announcements` or `audit-log`)
        name: String,
        /// Scaffold as an independent distributable Rust crate instead of an in-app plugin
        #[arg(long = "crate")]
        standalone_crate: bool,
        /// Use a local `crates/taoh` path (used with `--crate` for framework contributors)
        #[arg(long)]
        taoh_path: Option<PathBuf>,
        /// Pin the `taoh` dependency to a specific Git tag (used with `--crate`)
        #[arg(long)]
        taoh_tag: Option<String>,
    },
    /// Upgrade `taoh-cli` (and optionally sync project dependencies), or run `taoh upgrade fix`
    #[command(alias = "self-update", args_conflicts_with_subcommands = true)]
    Upgrade {
        #[command(subcommand)]
        action: Option<UpgradeSubcommand>,
        #[command(flatten)]
        args: UpgradeArgs,
    },
    /// Diagnose local Rust, Node.js, permissions, .env, and database connectivity
    Doctor,
    /// Generate TypeScript interfaces from Rust `#[taoh::input]`, `#[model]`, and `Serialize` structs
    #[command(name = "types:generate")]
    TypesGenerate {
        /// Output path relative to project root
        #[arg(long, default_value = "resources/js/types/generated.ts")]
        out: PathBuf,
    },
    /// Run the development stack (Rust server + queue worker + Vite Plus)
    Dev,
    /// Build frontend assets and release backend binary
    Build,
    /// Run the application test suite (`cargo test`)
    Test {
        /// Additional arguments forwarded to `cargo test`
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
    /// Run formatting, clippy, TypeScript, and Vite Plus checks
    Check,
    /// Print the Taoh CLI version
    Version,
    /// Forward any application command (`serve`, `migrate`, `route:list`, `plugins:list`, `rbac:list`, `list`, ...)
    #[command(external_subcommand)]
    App(Vec<OsString>),
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        None => run_app_command(&[OsString::from("list")]),
        Some(Commands::Version) => {
            print_banner("Full-stack Rust + React + Redux + Tailwind v4 + Vite Plus");
            ExitCode::SUCCESS
        }
        Some(Commands::New {
            name,
            db,
            minimal,
            taoh_path,
            taoh_tag,
        }) => {
            let source = TaohSource::from_args(taoh_path, taoh_tag);
            match scaffold::create_project(&name, db, minimal, &source) {
                Ok(target) => {
                    let preset = if minimal { "minimal" } else { "full-stack" };
                    println!(
                        "Created Taoh application at {} (database: {}, preset: {preset})",
                        target.display(),
                        db.connection_name()
                    );
                    println!("\nNext steps:");
                    println!("  cd {name}");
                    println!("  npm install");
                    println!("  taoh key:generate");
                    println!("  taoh migrate");
                    println!("  taoh dev");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::MakeRbac) => print_result(scaffold::scaffold_rbac()),
        Some(Commands::MakeAuth { jwt, force }) => print_result(generators::make_auth(jwt, force)),
        Some(Commands::MakeCrud { name }) => print_result(generators::make_crud(&name)),
        Some(Commands::MakeModel {
            name,
            migration,
            factory,
            policy,
            seeder,
        }) => print_result(generators::make_model(&name, migration, factory, policy, seeder)),
        Some(Commands::MakeSeeder { name }) => print_result(generators::make_seeder(&name)),
        Some(Commands::MakeMigration { name }) => print_result(generators::make_migration(&name)),
        Some(Commands::MakeHandler { name }) => print_result(generators::make_handler(&name)),
        Some(Commands::MakeMiddleware { name }) => print_result(generators::make_middleware(&name)),
        Some(Commands::MakeJob { name }) => print_result(generators::make_job(&name)),
        Some(Commands::MakeCommand { name }) => print_result(generators::make_command(&name)),
        Some(Commands::MakeExport { name, model }) => {
            print_result(generators::make_export(&name, model.as_deref()))
        }
        Some(Commands::MakeImport { name, model }) => {
            print_result(generators::make_import(&name, model.as_deref()))
        }
        Some(Commands::Upgrade { action, args }) => match action {
            Some(UpgradeSubcommand::Fix {
                check,
                dry_run,
                version,
            }) => upgrade::run_fix(FixOptions {
                check,
                dry_run,
                version,
            }),
            None => upgrade::run(UpgradeOptions {
                version: args.version,
                check: args.check,
                dry_run: args.dry_run,
                project: args.project,
                project_only: args.project_only,
            }),
        },
        Some(Commands::Doctor) => doctor::run(),
        Some(Commands::TypesGenerate { out }) => print_result(typegen::generate_types(&out)),
        Some(Commands::MakePlugin {
            name,
            standalone_crate,
            taoh_path,
            taoh_tag,
        }) => {
            let source = TaohSource::from_args(taoh_path, taoh_tag);
            match scaffold::create_plugin(&name, standalone_crate, &source) {
                Ok(summary) => {
                    println!("{summary}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(Commands::Dev) => {
            print_banner("Starting development stack (Rust server + queue worker + Vite Plus)");
            run_command("npm", &["run", "dev"])
        }
        Some(Commands::Build) => {
            let frontend = run_command("npm", &["run", "build"]);
            if frontend != ExitCode::SUCCESS {
                return frontend;
            }
            run_command("cargo", &["build", "--release"])
        }
        Some(Commands::Test { args }) => {
            let mut cmd_args = vec![OsString::from("test")];
            cmd_args.extend(args);
            run_os_command("cargo", &cmd_args)
        }
        Some(Commands::Check) => {
            for (bin, args) in [
                ("cargo", vec!["fmt", "--check"]),
                ("cargo", vec!["clippy", "--all-targets", "--", "-D", "warnings"]),
                ("npm", vec!["run", "types:check"]),
                ("npm", vec!["run", "check"]),
            ] {
                let code = run_command(bin, &args);
                if code != ExitCode::SUCCESS {
                    return code;
                }
            }
            ExitCode::SUCCESS
        }
        Some(Commands::App(args)) => run_app_command(&args),
    }
}

#[derive(Args, Debug, Clone, Default)]
struct UpgradeArgs {
    /// Install or target a specific release tag (e.g. `v0.3.0`); defaults to latest
    #[arg(long)]
    version: Option<String>,
    /// Check for a newer release without installing or modifying files
    #[arg(long)]
    check: bool,
    /// Preview upgrade actions without installing or modifying files
    #[arg(long)]
    dry_run: bool,
    /// Also sync pinned `taoh` / `taoh-*` dependencies in the current project's Cargo.toml
    #[arg(long)]
    project: bool,
    /// Only sync the current project's Cargo.toml without reinstalling the CLI binary
    #[arg(long)]
    project_only: bool,
}

#[derive(Subcommand, Debug, Clone)]
enum UpgradeSubcommand {
    /// Diagnose and safely repair common post-upgrade issues in a Taoh project
    Fix {
        /// Diagnose post-upgrade issues without modifying any files (exits non-zero if fixable issues exist)
        #[arg(long)]
        check: bool,
        /// Preview repairs that would be applied without modifying any files
        #[arg(long)]
        dry_run: bool,
        /// Target Taoh version/tag to align project dependencies with (e.g. `v0.3.0`)
        #[arg(long)]
        version: Option<String>,
    },
}

fn print_result(result: std::io::Result<String>) -> ExitCode {
    match result {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_banner(subtitle: &str) {
    let use_color = std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();

    if use_color {
        println!("\n\x1b[1;36m{TAOH_LOGO}\x1b[0m");
        println!("  \x1b[1mTaoh Framework CLI\x1b[0m \x1b[36mv{VERSION}\x1b[0m");
        println!("  \x1b[2m{subtitle}\x1b[0m\n");
    } else {
        println!("\n{TAOH_LOGO}");
        println!("  Taoh Framework CLI v{VERSION}");
        println!("  {subtitle}\n");
    }
}

fn run_app_command(args: &[OsString]) -> ExitCode {
    let mut cargo_args = vec![OsString::from("run"), OsString::from("--quiet"), OsString::from("--")];
    cargo_args.extend(args.iter().cloned());
    run_os_command("cargo", &cargo_args)
}

fn run_command(program: &str, args: &[&str]) -> ExitCode {
    let os_args: Vec<OsString> = args.iter().map(OsString::from).collect();
    run_os_command(program, &os_args)
}

fn run_os_command(program: &str, args: &[OsString]) -> ExitCode {
    match Command::new(program)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
    {
        Ok(status) => match status.code() {
            Some(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
            None => ExitCode::FAILURE,
        },
        Err(error) => {
            eprintln!("error: failed to execute `{program}`: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_upgrade_flags_and_alias() {
        let cli = Cli::try_parse_from(["taoh", "upgrade", "--check", "--project", "--version", "v0.3.1"]).unwrap();
        match cli.command {
            Some(Commands::Upgrade { action: None, args }) => {
                assert!(args.check);
                assert!(!args.dry_run);
                assert!(args.project);
                assert!(!args.project_only);
                assert_eq!(args.version.as_deref(), Some("v0.3.1"));
            }
            _ => panic!("expected upgrade command"),
        }

        let alias = Cli::try_parse_from(["taoh", "self-update", "--dry-run", "--project-only"]).unwrap();
        match alias.command {
            Some(Commands::Upgrade { action: None, args }) => {
                assert!(args.dry_run);
                assert!(args.project_only);
            }
            _ => panic!("expected self-update alias to map to upgrade"),
        }
    }

    #[test]
    fn parses_upgrade_fix_subcommand() {
        let cli = Cli::try_parse_from(["taoh", "upgrade", "fix", "--check", "--version", "v0.3.0"]).unwrap();
        match cli.command {
            Some(Commands::Upgrade {
                action:
                    Some(UpgradeSubcommand::Fix {
                        check,
                        dry_run,
                        version,
                    }),
                ..
            }) => {
                assert!(check);
                assert!(!dry_run);
                assert_eq!(version.as_deref(), Some("v0.3.0"));
            }
            _ => panic!("expected upgrade fix subcommand"),
        }

        let dry = Cli::try_parse_from(["taoh", "upgrade", "fix", "--dry-run"]).unwrap();
        match dry.command {
            Some(Commands::Upgrade {
                action: Some(UpgradeSubcommand::Fix { check, dry_run, .. }),
                ..
            }) => {
                assert!(!check);
                assert!(dry_run);
            }
            _ => panic!("expected upgrade fix --dry-run"),
        }
    }
}
