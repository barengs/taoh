mod scaffold;

use std::env;
use std::ffi::OsString;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

use clap::{Parser, Subcommand};

use crate::scaffold::{DatabaseDriver, TaohSource};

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
            taoh_path,
            taoh_tag,
        }) => {
            let source = TaohSource::from_args(taoh_path, taoh_tag);
            match scaffold::create_project(&name, db, &source) {
                Ok(target) => {
                    println!(
                        "Created Taoh application at {} (database: {})",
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
        Some(Commands::MakeRbac) => match scaffold::scaffold_rbac() {
            Ok(summary) => {
                println!("{summary}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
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
