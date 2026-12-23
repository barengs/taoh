use std::env;
use std::process::{Command, ExitCode, Stdio};

const DEFAULT_REPO: &str = "barengs/taoh";

pub fn run(version: Option<&str>) -> ExitCode {
    let repo = env::var("TAOH_REPO").unwrap_or_else(|_| DEFAULT_REPO.to_owned());
    let target_version = version.unwrap_or("latest");

    if !is_safe_token(&repo, true) {
        eprintln!("error: invalid TAOH_REPO `{repo}`");
        return ExitCode::FAILURE;
    }
    if !is_safe_token(target_version, false) {
        eprintln!("error: invalid version `{target_version}`");
        return ExitCode::FAILURE;
    }

    println!("Upgrading Taoh CLI from {repo} ({target_version})...");

    #[cfg(unix)]
    {
        let script_url = format!("https://raw.githubusercontent.com/{repo}/main/scripts/install.sh");
        let cmd = format!("curl -fsSL '{script_url}' | TAOH_REPO='{repo}' TAOH_VERSION='{target_version}' sh");
        run_shell("sh", &["-c", &cmd])
    }

    #[cfg(windows)]
    {
        let script_url = format!("https://raw.githubusercontent.com/{repo}/main/scripts/install.ps1");
        let cmd = format!(
            "$env:TAOH_REPO = '{repo}'; $env:TAOH_VERSION = '{target_version}'; irm '{script_url}' | iex"
        );
        run_shell("pwsh", &["-NoProfile", "-Command", &cmd])
    }
}

fn is_safe_token(value: &str, allow_slash: bool) -> bool {
    !value.is_empty()
        && value.chars().all(|ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') || (allow_slash && ch == '/')
        })
}

fn run_shell(program: &str, args: &[&str]) -> ExitCode {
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
            eprintln!("error: failed to launch `{program}`: {error}");
            ExitCode::FAILURE
        }
    }
}
