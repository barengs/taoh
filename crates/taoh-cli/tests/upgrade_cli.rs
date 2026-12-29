use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const TAOH_BIN: &str = env!("CARGO_BIN_EXE_taoh");

fn temp_project(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("taoh-cli-it-{label}-{}-{nanos}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn upgrade_help_documents_flags_and_fix_subcommand() {
    let out = Command::new(TAOH_BIN).args(["upgrade", "--help"]).output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("--version"));
    assert!(stdout.contains("--check"));
    assert!(stdout.contains("--dry-run"));
    assert!(stdout.contains("--project"));
    assert!(stdout.contains("--project-only"));
    assert!(stdout.contains("fix"));

    let fix_out = Command::new(TAOH_BIN)
        .args(["upgrade", "fix", "--help"])
        .output()
        .unwrap();
    assert!(fix_out.status.success());
    let fix_stdout = String::from_utf8_lossy(&fix_out.stdout);
    assert!(fix_stdout.contains("--check"));
    assert!(fix_stdout.contains("--dry-run"));
    assert!(fix_stdout.contains("--version"));
}

#[test]
fn upgrade_project_only_dry_run_and_apply_in_tempdir() {
    let dir = temp_project("project-only");
    let cargo_toml = dir.join("Cargo.toml");
    let initial = r#"[package]
name = "sample-app"
version = "0.1.0"
rust-version = "1.99"

[dependencies]
taoh = { git = "https://github.com/barengs/taoh.git", tag = "v0.2.11", features = ["database-postgres"] }
"#;
    fs::write(&cargo_toml, initial).unwrap();

    // Dry-run does not modify Cargo.toml
    let dry = Command::new(TAOH_BIN)
        .current_dir(&dir)
        .args(["upgrade", "--project-only", "--version", "v0.3.0", "--dry-run"])
        .output()
        .unwrap();
    assert!(dry.status.success(), "stderr: {}", String::from_utf8_lossy(&dry.stderr));
    let dry_out = String::from_utf8_lossy(&dry.stdout);
    assert!(dry_out.contains("v0.2.11 -> v0.3.0"));
    assert_eq!(fs::read_to_string(&cargo_toml).unwrap(), initial);

    // Real run updates Cargo.toml and suggests `taoh upgrade fix`
    let apply = Command::new(TAOH_BIN)
        .current_dir(&dir)
        .args(["upgrade", "--project-only", "--version", "v0.3.0"])
        .output()
        .unwrap();
    assert!(apply.status.success(), "stderr: {}", String::from_utf8_lossy(&apply.stderr));
    let apply_out = String::from_utf8_lossy(&apply.stdout);
    assert!(apply_out.contains("taoh upgrade fix"));
    assert!(fs::read_to_string(&cargo_toml).unwrap().contains("tag = \"v0.3.0\""));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn upgrade_fix_check_apply_and_recheck_in_tempdir() {
    let dir = temp_project("fix-flow");
    fs::create_dir_all(dir.join("public")).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        r#"[package]
name = "sample-app"
version = "0.1.0"
rust-version = "1.99"

[dependencies]
taoh = { git = "https://github.com/barengs/taoh.git", tag = "v0.2.10" }
taoh-http = { git = "https://github.com/barengs/taoh.git", tag = "v0.3.0" }
"#,
    )
    .unwrap();
    fs::write(dir.join("public/hot"), "http://localhost:5173").unwrap();
    fs::write(dir.join(".env.example"), "APP_NAME=Taoh\nAPP_KEY=\nNEW_FLAG=1\n").unwrap();
    fs::write(dir.join(".env"), "APP_NAME=UserApp\nAPP_KEY=kept-secret\n").unwrap();

    // --check exits non-zero when fixable issues exist and leaves files untouched
    let check = Command::new(TAOH_BIN)
        .current_dir(&dir)
        .args(["upgrade", "fix", "--check"])
        .output()
        .unwrap();
    assert!(!check.status.success());
    assert!(dir.join("public/hot").exists());
    assert!(!fs::read_to_string(dir.join(".env")).unwrap().contains("NEW_FLAG"));

    // --dry-run exits zero and leaves files untouched
    let dry = Command::new(TAOH_BIN)
        .current_dir(&dir)
        .args(["upgrade", "fix", "--dry-run"])
        .output()
        .unwrap();
    assert!(dry.status.success());
    assert!(dir.join("public/hot").exists());

    // Real fix applies repairs cleanly
    let fix = Command::new(TAOH_BIN)
        .current_dir(&dir)
        .args(["upgrade", "fix"])
        .output()
        .unwrap();
    assert!(fix.status.success(), "stderr: {}", String::from_utf8_lossy(&fix.stderr));
    let fix_out = String::from_utf8_lossy(&fix.stdout);
    assert!(fix_out.contains("[FIXED]"));
    assert!(!dir.join("public/hot").exists());
    assert!(fs::read_to_string(dir.join("Cargo.toml")).unwrap().contains("tag = \"v0.3.0\""));
    let env_after = fs::read_to_string(dir.join(".env")).unwrap();
    assert!(env_after.contains("APP_NAME=UserApp"));
    assert!(env_after.contains("APP_KEY=kept-secret"));
    assert!(env_after.contains("NEW_FLAG=1"));
    assert!(!fix_out.contains("kept-secret"));

    // Subsequent --check exits zero (idempotent)
    let recheck = Command::new(TAOH_BIN)
        .current_dir(&dir)
        .args(["upgrade", "fix", "--check"])
        .output()
        .unwrap();
    assert!(recheck.status.success(), "stdout: {}", String::from_utf8_lossy(&recheck.stdout));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn upgrade_rejects_unsafe_version_tokens() {
    let out = Command::new(TAOH_BIN)
        .args(["upgrade", "--version", "v0.3.0;echo-bad"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid version"));

    let fix_out = Command::new(TAOH_BIN)
        .args(["upgrade", "fix", "--version", "v0.3.0$(id)"])
        .output()
        .unwrap();
    assert!(!fix_out.status.success());
    assert!(String::from_utf8_lossy(&fix_out.stderr).contains("invalid version"));
}
