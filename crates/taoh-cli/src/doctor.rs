use std::collections::HashMap;
use std::env;
use std::fs;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Duration;

pub fn run() -> ExitCode {
    println!("Taoh Environment Doctor\n");

    let mut warnings = 0usize;
    let mut errors = 0usize;

    // 1. Rust / Cargo
    match tool_version("rustc", &["--version"]) {
        Some(ver) => {
            if rust_meets_minimum(&ver, 1, 99) {
                ok("Rust", &ver);
            } else {
                warn("Rust", &format!("{ver} (Taoh requires Rust >= 1.99; run `rustup update`)"));
                warnings += 1;
            }
        }
        None => {
            err("Rust", "rustc not found in PATH (install from https://rustup.rs)");
            errors += 1;
        }
    }

    match tool_version("cargo", &["--version"]) {
        Some(ver) => ok("Cargo", &ver),
        None => {
            err("Cargo", "cargo not found in PATH");
            errors += 1;
        }
    }

    // 2. Node.js / npm
    match tool_version("node", &["--version"]) {
        Some(ver) => ok("Node.js", &ver),
        None => {
            err("Node.js", "node not found in PATH (install LTS from https://nodejs.org)");
            errors += 1;
        }
    }

    match tool_version("npm", &["--version"]) {
        Some(ver) => ok("npm", &format!("v{ver}")),
        None => {
            warn("npm", "npm not found in PATH");
            warnings += 1;
        }
    }

    // 3. Ownership check on ~/.npm and local node_modules (prevents Vite EACCES)
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        let npm_cache = home.join(".npm");
        if npm_cache.exists() {
            if let Some(issue) = check_dir_writable(&npm_cache) {
                warn(
                    "~/.npm",
                    &format!("{issue} — fix with: sudo chown -R \"$(whoami):staff\" \"$HOME/.npm\""),
                );
                warnings += 1;
            } else {
                ok("~/.npm", "writable by current user");
            }
        }
    }

    let node_modules = Path::new("node_modules");
    if node_modules.exists() {
        if let Some(issue) = check_dir_writable(node_modules) {
            err(
                "node_modules",
                &format!("{issue} — fix with: sudo chown -R \"$(whoami):staff\" node_modules"),
            );
            errors += 1;
        } else {
            ok("node_modules", "present and writable");
        }
    } else if Path::new("package.json").exists() {
        warn("node_modules", "not installed yet (run `npm install`)");
        warnings += 1;
    }

    // 4. Project .env & database reachability
    let env_path = Path::new(".env");
    if env_path.exists() {
        let vars = parse_env_file(env_path);
        match vars.get("APP_KEY").map(String::as_str).filter(|v| !v.is_empty()) {
            Some(_) => ok("APP_KEY", "configured in .env"),
            None => {
                warn("APP_KEY", "empty in .env (run `taoh key:generate`)");
                warnings += 1;
            }
        }

        let conn = vars
            .get("DB_CONNECTION")
            .cloned()
            .unwrap_or_else(|| "postgres".to_owned());
        if conn == "sqlite" {
            let db_file = vars
                .get("DB_DATABASE")
                .or_else(|| vars.get("DB_NAME"))
                .cloned()
                .unwrap_or_else(|| "storage/app/database.sqlite".to_owned());
            ok("Database", &format!("sqlite ({db_file})"));
        } else if let Some(url) = vars
            .get("DATABASE_URL")
            .or_else(|| vars.get("DB_URL"))
            .filter(|v| !v.is_empty())
        {
            ok("Database", &format!("{conn} via DATABASE_URL ({})", redact_url(url)));
        } else {
            let host = vars
                .get("DB_HOST")
                .filter(|v| !v.is_empty())
                .cloned()
                .unwrap_or_else(|| "127.0.0.1".to_owned());
            let default_port = if conn == "mysql" || conn == "mariadb" {
                "3306"
            } else {
                "5432"
            };
            let port = vars
                .get("DB_PORT")
                .filter(|v| !v.is_empty())
                .cloned()
                .unwrap_or_else(|| default_port.to_owned());
            let db = vars
                .get("DB_DATABASE")
                .or_else(|| vars.get("DB_NAME"))
                .cloned()
                .unwrap_or_else(|| "(unset)".to_owned());
            let addr = format!("{host}:{port}");
            if tcp_reachable(&addr) {
                ok("Database", &format!("{conn} reachable at {addr} (db: {db})"));
            } else {
                warn(
                    "Database",
                    &format!("{conn} not reachable at {addr} (db: {db}) — ensure your DB server is running"),
                );
                warnings += 1;
            }
        }
    } else if Path::new("Cargo.toml").exists() && Path::new(".env.example").exists() {
        warn(".env", "missing (copy from `.env.example` and run `taoh key:generate`)");
        warnings += 1;
    }

    println!();
    if errors == 0 && warnings == 0 {
        println!("All checks passed.");
        ExitCode::SUCCESS
    } else if errors == 0 {
        println!("Completed with {warnings} warning(s).");
        ExitCode::SUCCESS
    } else {
        println!("Found {errors} error(s) and {warnings} warning(s).");
        ExitCode::FAILURE
    }
}

fn ok(label: &str, detail: &str) {
    println!("  [OK]   {label:<14} {detail}");
}

fn warn(label: &str, detail: &str) {
    println!("  [WARN] {label:<14} {detail}");
}

fn err(label: &str, detail: &str) {
    println!("  [ERR]  {label:<14} {detail}");
}

fn tool_version(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if text.is_empty() { None } else { Some(text) }
}

pub(crate) fn rust_meets_minimum(rustc_output: &str, min_major: u32, min_minor: u32) -> bool {
    let Some(version_token) = rustc_output.split_whitespace().nth(1) else {
        return true;
    };
    version_meets_minimum(version_token, min_major, min_minor)
}

pub(crate) fn version_meets_minimum(version_token: &str, min_major: u32, min_minor: u32) -> bool {
    let cleaned = version_token.trim().trim_start_matches('v');
    let mut parts = cleaned.split('.');
    let major = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    (major, minor) >= (min_major, min_minor)
}

pub(crate) fn check_dir_writable(dir: &Path) -> Option<String> {
    let probe = dir.join(format!(".taoh-doctor-probe-{}", std::process::id()));
    match fs::File::create(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            None
        }
        Err(error) => Some(format!("not writable ({error})")),
    }
}

pub(crate) fn parse_env_file(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(content) = fs::read_to_string(path) else {
        return map;
    };
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            let key = key.trim().trim_start_matches("export ").trim();
            let val = value.trim().trim_matches('"').trim_matches('\'');
            map.insert(key.to_owned(), val.to_owned());
        }
    }
    map
}

fn tcp_reachable(addr: &str) -> bool {
    let Ok(mut addrs) = addr.to_socket_addrs() else {
        return false;
    };
    let Some(first) = addrs.next() else {
        return false;
    };
    TcpStream::connect_timeout(&first, Duration::from_millis(1500)).is_ok()
}

fn redact_url(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    if let Some((_, host_part)) = rest.rsplit_once('@') {
        format!("{scheme}://***@{host_part}")
    } else {
        url.to_owned()
    }
}
