use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let starter_dir = manifest_dir.join("../../starter");

    println!("cargo::rerun-if-changed={}", starter_dir.display());

    let mut files = Vec::new();
    collect_files(&starter_dir, &starter_dir, &mut files);
    files.sort();

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let dest = out_dir.join("embedded_starter.rs");
    let mut out = fs::File::create(&dest).expect("create embedded_starter.rs");

    writeln!(out, "pub const EMBEDDED_STARTER: &[(&str, &[u8])] = &[").unwrap();
    for rel in &files {
        let abs = starter_dir.join(rel);
        println!("cargo::rerun-if-changed={}", abs.display());
        let rel_unix = rel.to_string_lossy().replace('\\', "/");
        let abs_str = abs.to_string_lossy().replace('\\', "/");
        writeln!(
            out,
            "    ({rel_unix:?}, include_bytes!({abs_str:?})),"
        )
        .unwrap();
    }
    writeln!(out, "];").unwrap();
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(root).expect("strip starter prefix");
        let rel_unix = rel.to_string_lossy().replace('\\', "/");

        if should_skip(&rel_unix) {
            continue;
        }

        if path.is_dir() {
            collect_files(root, &path, out);
        } else if path.is_file() {
            out.push(rel.to_path_buf());
        }
    }
}

fn should_skip(rel: &str) -> bool {
    let first = rel.split('/').next().unwrap_or("");
    if matches!(first, "node_modules" | "target" | ".git") {
        return true;
    }

    matches!(
        rel,
        ".env" | "package-lock.json" | "public/hot" | ".DS_Store"
    ) || rel.starts_with("public/build")
        || rel.ends_with("/.DS_Store")
}
