use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use crate::doctor;

const DEFAULT_REPO: &str = "barengs/taoh";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Default)]
pub struct UpgradeOptions {
    pub version: Option<String>,
    pub check: bool,
    pub dry_run: bool,
    pub project: bool,
    pub project_only: bool,
}

#[derive(Debug, Clone, Default)]
pub struct FixOptions {
    pub check: bool,
    pub dry_run: bool,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl SemVer {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let without_v = trimmed.strip_prefix('v').unwrap_or(trimmed);
        // Strip build metadata (`+...`) if present
        let core_and_pre = without_v.split('+').next()?;
        let (core, pre) = match core_and_pre.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_owned())),
            Some(_) => return None,
            None => (core_and_pre, None),
        };

        let mut parts = core.split('.');
        let major = parts.next()?.parse::<u64>().ok()?;
        let minor = parts.next()?.parse::<u64>().ok()?;
        let patch = parts.next()?.parse::<u64>().ok()?;
        if parts.next().is_some() {
            return None;
        }

        Some(Self {
            major,
            minor,
            patch,
            pre,
        })
    }

    pub fn to_version_string(&self) -> String {
        match &self.pre {
            Some(pre) => format!("{}.{}.{}-{pre}", self.major, self.minor, self.patch),
            None => format!("{}.{}.{}", self.major, self.minor, self.patch),
        }
    }

    pub fn to_tag_string(&self) -> String {
        format!("v{}", self.to_version_string())
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| compare_prerelease(self.pre.as_deref(), other.pre.as_deref()))
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_prerelease(a: Option<&str>, b: Option<&str>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(pa), Some(pb)) => {
            let mut ia = pa.split('.');
            let mut ib = pb.split('.');
            loop {
                match (ia.next(), ib.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(sa), Some(sb)) => {
                        let ord = match (sa.parse::<u64>(), sb.parse::<u64>()) {
                            (Ok(na), Ok(nb)) => na.cmp(&nb),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => sa.cmp(sb),
                        };
                        if ord != Ordering::Equal {
                            return ord;
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepSourceKind {
    GitTag(String),
    GitBranch(String),
    Version(String),
    LocalPath(String),
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaohDependency {
    pub crate_name: String,
    pub section: String,
    pub source: DepSourceKind,
}

impl TaohDependency {
    pub fn parsed_version(&self) -> Option<SemVer> {
        match &self.source {
            DepSourceKind::GitTag(tag) => SemVer::parse(tag),
            DepSourceKind::Version(ver) => SemVer::parse(ver),
            DepSourceKind::GitBranch(_) | DepSourceKind::LocalPath(_) | DepSourceKind::Other => None,
        }
    }

    pub fn display_source(&self) -> String {
        match &self.source {
            DepSourceKind::GitTag(tag) => format!("git tag `{tag}`"),
            DepSourceKind::GitBranch(branch) => format!("git branch `{branch}`"),
            DepSourceKind::Version(ver) => format!("version `{ver}`"),
            DepSourceKind::LocalPath(path) => format!("path `{path}`"),
            DepSourceKind::Other => "custom source".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CargoSyncResult {
    pub updated_deps: Vec<(String, String, String)>,
    pub unchanged_deps: Vec<TaohDependency>,
    pub skipped_deps: Vec<TaohDependency>,
    pub rewritten_content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixStatus {
    Fixed,
    WouldFix,
    Manual,
    Ok,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixItem {
    pub status: FixStatus,
    pub area: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct FixReport {
    pub items: Vec<FixItem>,
    pub needs_cargo_update: bool,
}

impl FixReport {
    fn push(&mut self, status: FixStatus, area: &str, message: impl Into<String>) {
        self.items.push(FixItem {
            status,
            area: area.to_owned(),
            message: message.into(),
        });
    }

    pub fn fixed_count(&self) -> usize {
        self.items.iter().filter(|i| i.status == FixStatus::Fixed).count()
    }

    pub fn would_fix_count(&self) -> usize {
        self.items.iter().filter(|i| i.status == FixStatus::WouldFix).count()
    }

    pub fn manual_count(&self) -> usize {
        self.items.iter().filter(|i| i.status == FixStatus::Manual).count()
    }

    pub fn ok_count(&self) -> usize {
        self.items.iter().filter(|i| i.status == FixStatus::Ok).count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionRelation {
    UpToDate,
    UpgradeAvailable,
    Downgrade,
    Unknown,
}

pub fn compare_version_labels(current: &str, target: &str) -> VersionRelation {
    match (SemVer::parse(current), SemVer::parse(target)) {
        (Some(cur), Some(tgt)) => match tgt.cmp(&cur) {
            Ordering::Greater => VersionRelation::UpgradeAvailable,
            Ordering::Equal => VersionRelation::UpToDate,
            Ordering::Less => VersionRelation::Downgrade,
        },
        _ => VersionRelation::Unknown,
    }
}

pub fn normalize_tag(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("latest") {
        return "latest".to_owned();
    }
    if let Some(ver) = SemVer::parse(trimmed) {
        return ver.to_tag_string();
    }
    trimmed.to_owned()
}

pub fn is_safe_token(value: &str, allow_slash: bool) -> bool {
    !value.is_empty()
        && value.chars().all(|ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') || (allow_slash && ch == '/')
        })
}

/// Extracts `"tag_name"` from a GitHub Releases API JSON response without external JSON dependencies.
pub fn extract_json_tag_name(json: &str) -> Option<String> {
    let needle = "\"tag_name\"";
    let start = json.find(needle)?;
    let after_key = &json[start + needle.len()..];
    let after_colon = after_key.trim_start().strip_prefix(':')?;
    let after_quote = after_colon.trim_start().strip_prefix('"')?;
    let mut out = String::new();
    let mut escaped = false;
    for ch in after_quote.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return if out.is_empty() { None } else { Some(out) };
        } else {
            out.push(ch);
        }
    }
    None
}

pub fn run(options: UpgradeOptions) -> ExitCode {
    let repo = env::var("TAOH_REPO").unwrap_or_else(|_| DEFAULT_REPO.to_owned());
    if !is_safe_token(&repo, true) {
        eprintln!("error: invalid TAOH_REPO `{repo}`");
        return ExitCode::FAILURE;
    }

    if let Some(raw_ver) = options.version.as_deref()
        && !is_safe_token(raw_ver, false)
    {
        eprintln!("error: invalid version `{raw_ver}`");
        return ExitCode::FAILURE;
    }

    let current_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    run_with_resolver(
        &repo,
        CURRENT_VERSION,
        &current_dir,
        &options,
        fetch_latest_release_tag,
        run_installer,
    )
}

pub fn run_fix(options: FixOptions) -> ExitCode {
    if let Some(raw_ver) = options.version.as_deref()
        && !is_safe_token(raw_ver, false)
    {
        eprintln!("error: invalid version `{raw_ver}`");
        return ExitCode::FAILURE;
    }

    let current_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let report = run_fix_in(&current_dir, CURRENT_VERSION, &options);
    print_fix_report(&report, &options);

    if options.check && report.would_fix_count() > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn run_with_resolver<F, I>(
    repo: &str,
    current_version: &str,
    project_root: &Path,
    options: &UpgradeOptions,
    resolve_latest: F,
    install_cli: I,
) -> ExitCode
where
    F: FnOnce(&str) -> io::Result<String>,
    I: FnOnce(&str, &str) -> ExitCode,
{
    let current_tag = normalize_tag(current_version);
    let explicit_version = options.version.as_deref().map(normalize_tag);
    let target_tag = match explicit_version.clone() {
        Some(tag) => tag,
        None => match resolve_latest(repo) {
            Ok(tag) => normalize_tag(&tag),
            Err(error) => {
                if options.check {
                    eprintln!("error: failed to check latest release from {repo}: {error}");
                    return ExitCode::FAILURE;
                }
                if options.project_only {
                    current_tag.clone()
                } else {
                    eprintln!(
                        "warning: could not resolve latest release tag from {repo} ({error}); falling back to `latest`"
                    );
                    "latest".to_owned()
                }
            }
        },
    };

    if !is_safe_token(&target_tag, false) {
        eprintln!("error: invalid resolved version tag `{target_tag}`");
        return ExitCode::FAILURE;
    }

    let relation = compare_version_labels(&current_tag, &target_tag);
    let is_preview = options.check || options.dry_run;
    let project_deps = detect_project_deps(project_root);

    println!("Taoh Upgrade\n");
    println!("  Repository:   {repo}");
    println!("  Current CLI:  {current_tag}");
    match relation {
        VersionRelation::UpgradeAvailable => println!("  Target CLI:   {target_tag} (upgrade available)"),
        VersionRelation::UpToDate => println!("  Target CLI:   {target_tag} (already up to date)"),
        VersionRelation::Downgrade => println!("  Target CLI:   {target_tag} (downgrade from {current_tag})"),
        VersionRelation::Unknown => println!("  Target CLI:   {target_tag}"),
    }

    if !project_deps.is_empty() {
        println!("\nDetected Taoh project dependencies in Cargo.toml:");
        for dep in &project_deps {
            println!("  - {}: {}", dep.crate_name, dep.display_source());
        }
    }

    if options.project_only && project_deps.is_empty() {
        eprintln!("\nerror: no Taoh dependencies found in Cargo.toml (cannot run --project-only).");
        return ExitCode::FAILURE;
    }

    let should_install_cli = !options.project_only
        && (explicit_version.is_some()
            || !matches!(relation, VersionRelation::UpToDate));

    let should_sync_project = !project_deps.is_empty() && (options.project || options.project_only);

    if is_preview {
        println!("\nPlanned actions ({}):", if options.check { "check" } else { "dry-run" });
        if options.project_only {
            println!("  - CLI binary: skipped (--project-only)");
        } else if should_install_cli {
            println!("  - CLI binary: upgrade {current_tag} -> {target_tag} via {repo} release installer");
        } else {
            println!("  - CLI binary: no change needed (already at {current_tag})");
        }

        if should_sync_project {
            preview_project_sync(project_root, &target_tag);
        } else if let Some(hint) = outdated_project_hint(&project_deps, &target_tag) {
            println!("  - Project:    {hint}");
        }

        println!("\nNo files were modified.");
        return ExitCode::SUCCESS;
    }

    println!();
    if should_install_cli {
        println!("Upgrading Taoh CLI: {current_tag} -> {target_tag}...");
        let code = install_cli(repo, &target_tag);
        if code != ExitCode::SUCCESS {
            eprintln!(
                "\nerror: CLI upgrade failed. Run `taoh doctor` to inspect your environment, or `taoh upgrade fix` inside your project."
            );
            return code;
        }
    } else if !options.project_only {
        println!("Taoh CLI is already up to date ({current_tag}).");
    }

    if should_sync_project {
        match apply_project_sync(project_root, &target_tag, false) {
            Ok(sync) => {
                if !sync.updated_deps.is_empty() {
                    println!("\nUpdated project Cargo.toml dependencies:");
                    for (name, old_val, new_val) in &sync.updated_deps {
                        println!("  - {name}: {old_val} -> {new_val}");
                    }
                    println!("\nNext step: run `cargo update -p taoh` and `taoh migrate` in this project.");
                } else {
                    println!("\nProject Cargo.toml dependencies are already aligned with {target_tag}.");
                }
                for skipped in &sync.skipped_deps {
                    println!(
                        "  - skipped {} ({}) — kept as configured",
                        skipped.crate_name,
                        skipped.display_source()
                    );
                }
            }
            Err(error) => {
                eprintln!("\nerror: failed to update Cargo.toml: {error}");
                return ExitCode::FAILURE;
            }
        }
    } else if let Some(hint) = outdated_project_hint(&project_deps, &target_tag) {
        println!("\nTip: {hint}");
    }

    println!("\nIf you encounter any post-upgrade issues, run: taoh upgrade fix");
    ExitCode::SUCCESS
}

fn outdated_project_hint(deps: &[TaohDependency], target_tag: &str) -> Option<String> {
    let target_ver = SemVer::parse(target_tag)?;
    let has_older = deps.iter().any(|dep| match dep.parsed_version() {
        Some(v) => v < target_ver,
        None => false,
    });
    if has_older {
        Some(format!(
            "project pins an older Taoh version; run `taoh upgrade --project-only --version {target_tag}` (or `taoh upgrade fix --version {target_tag}`) to align Cargo.toml."
        ))
    } else {
        None
    }
}

fn preview_project_sync(project_root: &Path, target_tag: &str) {
    if SemVer::parse(target_tag).is_none() {
        println!("  - Project:    cannot align Cargo.toml to `{target_tag}` without a concrete semver tag");
        return;
    }
    match apply_project_sync(project_root, target_tag, true) {
        Ok(sync) => {
            if sync.updated_deps.is_empty() {
                println!("  - Project:    Cargo.toml dependencies are already aligned with {target_tag}");
            } else {
                for (name, old_val, new_val) in &sync.updated_deps {
                    println!("  - Project:    would update `{name}` in Cargo.toml: {old_val} -> {new_val}");
                }
            }
            for skipped in &sync.skipped_deps {
                println!(
                    "  - Project:    would keep `{}` ({})",
                    skipped.crate_name,
                    skipped.display_source()
                );
            }
        }
        Err(error) => {
            println!("  - Project:    could not inspect Cargo.toml ({error})");
        }
    }
}

fn apply_project_sync(project_root: &Path, target_tag: &str, dry_run: bool) -> io::Result<CargoSyncResult> {
    let cargo_toml = project_root.join("Cargo.toml");
    let content = fs::read_to_string(&cargo_toml)?;
    let result = sync_cargo_toml_content(&content, target_tag);
    if !dry_run && !result.updated_deps.is_empty() {
        fs::write(&cargo_toml, &result.rewritten_content)?;
    }
    Ok(result)
}

pub fn detect_project_deps(project_root: &Path) -> Vec<TaohDependency> {
    let cargo_toml = project_root.join("Cargo.toml");
    let Ok(content) = fs::read_to_string(cargo_toml) else {
        return Vec::new();
    };
    parse_taoh_dependencies(&content)
}

pub fn is_taoh_crate(name: &str) -> bool {
    name == "taoh" || name.starts_with("taoh-")
}

pub fn parse_taoh_dependencies(content: &str) -> Vec<TaohDependency> {
    let mut deps = Vec::new();
    let mut current_section = String::new();

    for raw_line in content.lines() {
        let code = strip_toml_comment(raw_line).trim();
        if code.is_empty() {
            continue;
        }
        if let Some(section) = parse_section_header(code) {
            current_section = section.to_owned();
            continue;
        }

        if let Some(sub_crate) = dependency_subtable_crate(&current_section) {
            if let Some((key, value)) = code.split_once('=') {
                let key = key.trim();
                let val = value.trim();
                if matches!(key, "tag" | "branch" | "version" | "path") {
                    let source = classify_kv_source(key, val);
                    if let Some(existing) = deps
                        .iter_mut()
                        .find(|d: &&mut TaohDependency| d.section == current_section && d.crate_name == sub_crate)
                    {
                        if matches!(existing.source, DepSourceKind::Other)
                            || (key == "tag" || key == "path" || key == "branch")
                        {
                            existing.source = source;
                        }
                    } else {
                        deps.push(TaohDependency {
                            crate_name: sub_crate.to_owned(),
                            section: current_section.clone(),
                            source,
                        });
                    }
                }
            }
            continue;
        }

        if !is_dependency_section(&current_section) {
            continue;
        }

        if let Some((lhs, rhs)) = code.split_once('=') {
            let crate_name = lhs.trim().trim_matches('"').trim_matches('\'');
            if !is_taoh_crate(crate_name) {
                continue;
            }
            let source = parse_dep_rhs(rhs.trim());
            deps.push(TaohDependency {
                crate_name: crate_name.to_owned(),
                section: current_section.clone(),
                source,
            });
        }
    }

    deps
}

pub fn sync_cargo_toml_content(content: &str, target_tag: &str) -> CargoSyncResult {
    let mut result = CargoSyncResult::default();
    let Some(target_ver) = SemVer::parse(target_tag) else {
        result.rewritten_content = content.to_owned();
        return result;
    };
    let normalized_tag = target_ver.to_tag_string();
    let normalized_ver = target_ver.to_version_string();

    let trailing_newline = content.ends_with('\n');
    let mut current_section = String::new();
    let mut out_lines: Vec<String> = Vec::new();

    for raw_line in content.lines() {
        let code = strip_toml_comment(raw_line).trim();
        if let Some(section) = parse_section_header(code) {
            current_section = section.to_owned();
            out_lines.push(raw_line.to_owned());
            continue;
        }

        if let Some(sub_crate) = dependency_subtable_crate(&current_section) {
            let (updated_line, change, skipped) =
                rewrite_subtable_line(raw_line, sub_crate, &current_section, &normalized_tag, &normalized_ver);
            if let Some((name, old_val, new_val)) = change {
                result.updated_deps.push((name, old_val, new_val));
            } else if let Some(dep) = skipped {
                if matches!(dep.source, DepSourceKind::LocalPath(_) | DepSourceKind::GitBranch(_)) {
                    result.skipped_deps.push(dep);
                } else {
                    result.unchanged_deps.push(dep);
                }
            }
            out_lines.push(updated_line);
            continue;
        }

        if is_dependency_section(&current_section) {
            let (updated_line, change, dep_status) =
                rewrite_dependency_line(raw_line, &current_section, &normalized_tag, &normalized_ver);
            if let Some((name, old_val, new_val)) = change {
                result.updated_deps.push((name, old_val, new_val));
            } else if let Some(dep) = dep_status {
                if matches!(dep.source, DepSourceKind::LocalPath(_) | DepSourceKind::GitBranch(_)) {
                    result.skipped_deps.push(dep);
                } else {
                    result.unchanged_deps.push(dep);
                }
            }
            out_lines.push(updated_line);
            continue;
        }

        out_lines.push(raw_line.to_owned());
    }

    let mut rewritten = out_lines.join("\n");
    if trailing_newline {
        rewritten.push('\n');
    }
    result.rewritten_content = rewritten;
    result
}

fn rewrite_subtable_line(
    raw_line: &str,
    crate_name: &str,
    section: &str,
    target_tag: &str,
    target_ver: &str,
) -> (String, Option<(String, String, String)>, Option<TaohDependency>) {
    let (code_part, comment_part) = split_toml_comment(raw_line);
    let Some((key_raw, val_raw)) = code_part.split_once('=') else {
        return (raw_line.to_owned(), None, None);
    };
    let key = key_raw.trim();
    let val = val_raw.trim();

    if key == "tag" {
        if let Some(old) = unquote_toml_string(val) {
            if SemVer::parse(&old).is_some() && old != target_tag {
                let replaced = replace_quoted_value(raw_line, val, target_tag);
                return (replaced, Some((crate_name.to_owned(), old, target_tag.to_owned())), None);
            }
            return (
                raw_line.to_owned(),
                None,
                Some(TaohDependency {
                    crate_name: crate_name.to_owned(),
                    section: section.to_owned(),
                    source: DepSourceKind::GitTag(old),
                }),
            );
        }
    } else if key == "version" {
        if let Some(old) = unquote_toml_string(val) {
            if SemVer::parse(&old).is_some() && old != target_ver {
                let new_val = preserve_prefix(&old, target_ver);
                if new_val != old {
                    let replaced = format!("{}{}", replace_quoted_value(code_part, val, &new_val), comment_part);
                    return (replaced, Some((crate_name.to_owned(), old, new_val)), None);
                }
            }
            return (
                raw_line.to_owned(),
                None,
                Some(TaohDependency {
                    crate_name: crate_name.to_owned(),
                    section: section.to_owned(),
                    source: DepSourceKind::Version(old),
                }),
            );
        }
    } else if key == "branch" || key == "path" {
        return (
            raw_line.to_owned(),
            None,
            Some(TaohDependency {
                crate_name: crate_name.to_owned(),
                section: section.to_owned(),
                source: classify_kv_source(key, val),
            }),
        );
    }

    (raw_line.to_owned(), None, None)
}

fn rewrite_dependency_line(
    raw_line: &str,
    section: &str,
    target_tag: &str,
    target_ver: &str,
) -> (String, Option<(String, String, String)>, Option<TaohDependency>) {
    let (code_part, comment_part) = split_toml_comment(raw_line);
    let Some((lhs, rhs)) = code_part.split_once('=') else {
        return (raw_line.to_owned(), None, None);
    };
    let crate_name = lhs.trim().trim_matches('"').trim_matches('\'');
    if !is_taoh_crate(crate_name) {
        return (raw_line.to_owned(), None, None);
    }

    let trimmed_rhs = rhs.trim();
    if let Some(old) = unquote_toml_string(trimmed_rhs) {
        if SemVer::parse(&old).is_some() {
            let new_val = preserve_prefix(&old, target_ver);
            if new_val != old {
                let updated = format!(
                    "{lhs}={}{comment_part}",
                    replace_quoted_value(rhs, trimmed_rhs, &new_val)
                );
                return (updated, Some((crate_name.to_owned(), old, new_val)), None);
            }
        }
        return (
            raw_line.to_owned(),
            None,
            Some(TaohDependency {
                crate_name: crate_name.to_owned(),
                section: section.to_owned(),
                source: DepSourceKind::Version(old),
            }),
        );
    }

    if trimmed_rhs.starts_with('{') && trimmed_rhs.ends_with('}') {
        let source = parse_dep_rhs(trimmed_rhs);
        match &source {
            DepSourceKind::GitTag(old) if SemVer::parse(old).is_some() && old != target_tag => {
                if let Some(updated_code) = replace_inline_field(code_part, "tag", old, target_tag) {
                    return (
                        format!("{updated_code}{comment_part}"),
                        Some((crate_name.to_owned(), old.clone(), target_tag.to_owned())),
                        None,
                    );
                }
            }
            DepSourceKind::Version(old) if SemVer::parse(old).is_some() => {
                let new_val = preserve_prefix(old, target_ver);
                if new_val != *old
                    && let Some(updated_code) = replace_inline_field(code_part, "version", old, &new_val)
                {
                    return (
                        format!("{updated_code}{comment_part}"),
                        Some((crate_name.to_owned(), old.clone(), new_val)),
                        None,
                    );
                }
            }
            _ => {}
        }
        return (
            raw_line.to_owned(),
            None,
            Some(TaohDependency {
                crate_name: crate_name.to_owned(),
                section: section.to_owned(),
                source,
            }),
        );
    }

    (raw_line.to_owned(), None, None)
}

fn preserve_prefix(old: &str, new_without_v: &str) -> String {
    if old.starts_with('v') {
        format!("v{new_without_v}")
    } else {
        new_without_v.to_owned()
    }
}

fn replace_quoted_value(segment: &str, quoted_token: &str, new_value: &str) -> String {
    let quote = quoted_token.chars().next().unwrap_or('"');
    let replacement = format!("{quote}{new_value}{quote}");
    segment.replacen(quoted_token, &replacement, 1)
}

fn replace_inline_field(line: &str, key: &str, old_val: &str, new_val: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let key_bytes = key.as_bytes();
    let mut i = 0usize;
    while i + key_bytes.len() < bytes.len() {
        if &bytes[i..i + key_bytes.len()] == key_bytes {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_';
            let mut j = i + key_bytes.len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if prev_ok && j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                    let quote = bytes[j] as char;
                    let expected = format!("{quote}{old_val}{quote}");
                    if line[j..].starts_with(&expected) {
                        let replacement = format!("{quote}{new_val}{quote}");
                        return Some(format!(
                            "{}{replacement}{}",
                            &line[..j],
                            &line[j + expected.len()..]
                        ));
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn split_toml_comment(line: &str) -> (&str, &str) {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '\'' && !in_double {
            in_single = !in_single;
        } else if ch == '"' && !in_single {
            in_double = !in_double;
        } else if ch == '#' && !in_single && !in_double {
            return (&line[..idx], &line[idx..]);
        }
    }
    (line, "")
}

fn strip_toml_comment(line: &str) -> &str {
    split_toml_comment(line).0
}

fn parse_section_header(trimmed: &str) -> Option<&str> {
    let inner = trimmed.strip_prefix('[')?.strip_suffix(']')?;
    if inner.starts_with('[') {
        return None;
    }
    Some(inner.trim())
}

fn is_dependency_section(section: &str) -> bool {
    matches!(
        section,
        "dependencies" | "dev-dependencies" | "build-dependencies" | "workspace.dependencies"
    ) || (section.starts_with("target.")
        && (section.ends_with(".dependencies")
            || section.ends_with(".dev-dependencies")
            || section.ends_with(".build-dependencies")))
}

fn dependency_subtable_crate(section: &str) -> Option<&str> {
    for prefix in [
        "dependencies.",
        "dev-dependencies.",
        "build-dependencies.",
        "workspace.dependencies.",
    ] {
        if let Some(rest) = section.strip_prefix(prefix) {
            let name = rest.trim().trim_matches('"').trim_matches('\'');
            if is_taoh_crate(name) && !name.contains('.') {
                return Some(name);
            }
        }
    }
    None
}

fn parse_dep_rhs(rhs: &str) -> DepSourceKind {
    if let Some(ver) = unquote_toml_string(rhs) {
        return DepSourceKind::Version(ver);
    }
    if let Some(inner) = rhs.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        let mut tag = None;
        let mut branch = None;
        let mut version = None;
        let mut path = None;
        for part in split_inline_table(inner) {
            if let Some((k, v)) = part.split_once('=') {
                let k = k.trim();
                let v = v.trim();
                match k {
                    "tag" => tag = unquote_toml_string(v),
                    "branch" => branch = unquote_toml_string(v),
                    "version" => version = unquote_toml_string(v),
                    "path" => path = unquote_toml_string(v),
                    _ => {}
                }
            }
        }
        if let Some(t) = tag {
            return DepSourceKind::GitTag(t);
        }
        if let Some(p) = path {
            return DepSourceKind::LocalPath(p);
        }
        if let Some(b) = branch {
            return DepSourceKind::GitBranch(b);
        }
        if let Some(v) = version {
            return DepSourceKind::Version(v);
        }
    }
    DepSourceKind::Other
}

fn split_inline_table(inner: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    let mut bracket_depth = 0usize;

    for (idx, ch) in inner.char_indices() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '[' if !in_single && !in_double => bracket_depth += 1,
            ']' if !in_single && !in_double => bracket_depth = bracket_depth.saturating_sub(1),
            ',' if !in_single && !in_double && bracket_depth == 0 => {
                parts.push(inner[start..idx].trim());
                start = idx + 1;
            }
            _ => {}
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

fn classify_kv_source(key: &str, val: &str) -> DepSourceKind {
    let unquoted = unquote_toml_string(val).unwrap_or_else(|| val.to_owned());
    match key {
        "tag" => DepSourceKind::GitTag(unquoted),
        "branch" => DepSourceKind::GitBranch(unquoted),
        "version" => DepSourceKind::Version(unquoted),
        "path" => DepSourceKind::LocalPath(unquoted),
        _ => DepSourceKind::Other,
    }
}

fn unquote_toml_string(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        Some(inner.to_owned())
    } else {
        trimmed
            .strip_prefix('\'')
            .and_then(|s| s.strip_suffix('\''))
            .map(str::to_owned)
    }
}

/// Runs safe, idempotent post-upgrade diagnostics and repairs inside `root`.
pub fn run_fix_in(root: &Path, cli_version: &str, options: &FixOptions) -> FixReport {
    let mut report = FixReport::default();
    let dry_run = options.dry_run || options.check;

    check_and_fix_cargo_toml(root, cli_version, options.version.as_deref(), dry_run, &mut report);
    check_and_fix_stale_artifacts(root, dry_run, &mut report);
    check_and_fix_env_file(root, dry_run, &mut report);
    check_frontend_project(root, &mut report);
    check_v03_migrations_and_config(root, &mut report);

    report
}

fn check_and_fix_cargo_toml(
    root: &Path,
    cli_version: &str,
    explicit_version: Option<&str>,
    dry_run: bool,
    report: &mut FixReport,
) {
    let cargo_toml = root.join("Cargo.toml");
    if !cargo_toml.exists() {
        report.push(
            FixStatus::Manual,
            "Cargo.toml",
            "no Cargo.toml found in current directory; run inside a Taoh project to check dependencies",
        );
        return;
    }

    let Ok(content) = fs::read_to_string(&cargo_toml) else {
        report.push(FixStatus::Manual, "Cargo.toml", "failed to read Cargo.toml");
        return;
    };

    // Check rust-version (MSRV >= 1.99 required by Taoh)
    if let Some(msrv) = parse_package_rust_version(&content) {
        if doctor::version_meets_minimum(&msrv, 1, 99) {
            report.push(FixStatus::Ok, "rust-version", format!("MSRV {msrv} meets Taoh >= 1.99"));
        } else {
            report.push(
                FixStatus::Manual,
                "rust-version",
                format!("Cargo.toml sets rust-version = \"{msrv}\" (Taoh requires >= 1.99); update manually and run `rustup update`"),
            );
        }
    }

    let deps = parse_taoh_dependencies(&content);
    if deps.is_empty() {
        report.push(
            FixStatus::Ok,
            "Cargo.toml",
            "no `taoh` or `taoh-*` dependencies declared in Cargo.toml",
        );
        return;
    }

    let pinned_versions: Vec<SemVer> = deps.iter().filter_map(TaohDependency::parsed_version).collect();
    let distinct_versions: BTreeSet<String> = pinned_versions.iter().map(SemVer::to_version_string).collect();

    let target_tag = if let Some(raw) = explicit_version {
        if let Some(ver) = SemVer::parse(raw) {
            Some(ver.to_tag_string())
        } else {
            report.push(
                FixStatus::Manual,
                "Cargo.toml",
                format!("invalid --version `{raw}` (expected semver like `v0.3.0`)"),
            );
            return;
        }
    } else if distinct_versions.len() > 1 {
        // Align mismatched taoh* dependencies to the highest semver currently declared
        pinned_versions.iter().max().map(SemVer::to_tag_string)
    } else {
        None
    };

    if let Some(tag) = target_tag {
        let sync = sync_cargo_toml_content(&content, &tag);
        if !sync.updated_deps.is_empty() {
            if !dry_run && let Err(error) = fs::write(&cargo_toml, &sync.rewritten_content) {
                report.push(
                    FixStatus::Manual,
                    "Cargo.toml",
                    format!("failed to write updated Cargo.toml: {error}"),
                );
                return;
            }
            let status = if dry_run { FixStatus::WouldFix } else { FixStatus::Fixed };
            for (name, old_val, new_val) in &sync.updated_deps {
                let verb = if dry_run { "would align" } else { "aligned" };
                report.push(status.clone(), "Cargo.toml", format!("{verb} `{name}`: {old_val} -> {new_val}"));
            }
            report.needs_cargo_update = true;
        } else {
            report.push(
                FixStatus::Ok,
                "Cargo.toml",
                format!("all pinned taoh dependencies match {tag}"),
            );
        }
    } else if let Some(only_ver) = pinned_versions.first() {
        let cur_tag = only_ver.to_tag_string();
        if let Some(cli_ver) = SemVer::parse(cli_version) {
            if only_ver < &cli_ver {
                report.push(
                    FixStatus::Manual,
                    "Cargo.toml",
                    format!(
                        "all taoh crates are aligned at {cur_tag}, older than CLI v{}; run `taoh upgrade --project-only --version v{}` and `cargo update -p taoh` when ready",
                        cli_ver.to_version_string(),
                        cli_ver.to_version_string()
                    ),
                );
            } else {
                report.push(
                    FixStatus::Ok,
                    "Cargo.toml",
                    format!("all pinned taoh dependencies are aligned at {cur_tag}"),
                );
            }
        }
    } else {
        for dep in &deps {
            report.push(
                FixStatus::Ok,
                "Cargo.toml",
                format!("`{}` uses {} (left untouched)", dep.crate_name, dep.display_source()),
            );
        }
    }

    if report.needs_cargo_update || (root.join("Cargo.lock").exists() && explicit_version.is_some()) {
        report.push(
            FixStatus::Manual,
            "Cargo.lock",
            "run `cargo update -p taoh` after dependency version changes to refresh Cargo.lock",
        );
    }
}

fn parse_package_rust_version(content: &str) -> Option<String> {
    let mut in_package = false;
    for raw_line in content.lines() {
        let code = strip_toml_comment(raw_line).trim();
        if let Some(section) = parse_section_header(code) {
            in_package = section == "package";
            continue;
        }
        if in_package
            && let Some((k, v)) = code.split_once('=')
            && k.trim() == "rust-version"
        {
            return unquote_toml_string(v.trim());
        }
    }
    None
}

fn check_and_fix_stale_artifacts(root: &Path, dry_run: bool, report: &mut FixReport) {
    let hot_file = root.join("public/hot");
    if hot_file.exists() {
        remove_artifact(&hot_file, false, dry_run, "public/hot", "stale Vite dev marker from previous session", report);
    } else {
        report.push(FixStatus::Ok, "public/hot", "no stale HMR marker file");
    }

    let vite_cache = root.join("node_modules/.vite");
    if vite_cache.exists() {
        remove_artifact(
            &vite_cache,
            true,
            dry_run,
            "node_modules/.vite",
            "stale Vite pre-bundle cache",
            report,
        );
    }
}

fn remove_artifact(
    path: &Path,
    is_dir: bool,
    dry_run: bool,
    area: &str,
    reason: &str,
    report: &mut FixReport,
) {
    if dry_run {
        report.push(FixStatus::WouldFix, area, format!("would remove {reason}"));
        return;
    }
    let res = if is_dir {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    match res {
        Ok(()) => report.push(FixStatus::Fixed, area, format!("removed {reason}")),
        Err(error) => report.push(FixStatus::Manual, area, format!("failed to remove {reason}: {error}")),
    }
}

fn check_and_fix_env_file(root: &Path, dry_run: bool, report: &mut FixReport) {
    let env_path = root.join(".env");
    let example_path = root.join(".env.example");

    if !env_path.exists() {
        if example_path.exists() && root.join("Cargo.toml").exists() {
            if dry_run {
                report.push(
                    FixStatus::WouldFix,
                    ".env",
                    "would create .env from .env.example (no existing .env found)",
                );
            } else {
                match fs::copy(&example_path, &env_path) {
                    Ok(_) => {
                        report.push(FixStatus::Fixed, ".env", "created .env from .env.example");
                        report.push(
                            FixStatus::Manual,
                            "APP_KEY",
                            "run `taoh key:generate` to populate APP_KEY in .env",
                        );
                    }
                    Err(error) => report.push(FixStatus::Manual, ".env", format!("failed to copy .env.example: {error}")),
                }
            }
        }
        return;
    }

    let current_vars = doctor::parse_env_file(&env_path);
    if example_path.exists() {
        let missing_entries = find_missing_env_entries(&example_path, &current_vars.keys().cloned().collect());
        if missing_entries.is_empty() {
            report.push(FixStatus::Ok, ".env", "all keys from .env.example are present");
        } else if dry_run {
            let keys: Vec<&str> = missing_entries.iter().map(|(k, _)| k.as_str()).collect();
            report.push(
                FixStatus::WouldFix,
                ".env",
                format!("would append {} missing key(s) from .env.example: {}", keys.len(), keys.join(", ")),
            );
        } else {
            let Ok(mut existing) = fs::read_to_string(&env_path) else {
                report.push(FixStatus::Manual, ".env", "failed to read .env for key sync");
                return;
            };
            if !existing.ends_with('\n') && !existing.is_empty() {
                existing.push('\n');
            }
            existing.push_str("\n# Added by `taoh upgrade fix`\n");
            let mut key_names = Vec::new();
            for (key, line) in &missing_entries {
                existing.push_str(line);
                existing.push('\n');
                key_names.push(key.as_str());
            }
            match fs::write(&env_path, existing) {
                Ok(()) => report.push(
                    FixStatus::Fixed,
                    ".env",
                    format!(
                        "appended {} missing key(s) from .env.example: {}",
                        key_names.len(),
                        key_names.join(", ")
                    ),
                ),
                Err(error) => report.push(FixStatus::Manual, ".env", format!("failed to update .env: {error}")),
            }
        }
    }

    // Never print secret values; only check presence/boolean safety.
    if current_vars
        .get("APP_KEY")
        .map(String::as_str)
        .filter(|v| !v.is_empty())
        .is_none()
    {
        report.push(
            FixStatus::Manual,
            "APP_KEY",
            "APP_KEY is empty in .env; run `taoh key:generate`",
        );
    }

    let app_env = current_vars.get("APP_ENV").map(|s| s.to_ascii_lowercase());
    let app_debug = current_vars.get("APP_DEBUG").map(|s| s.to_ascii_lowercase());
    if matches!(app_env.as_deref(), Some("production" | "prod"))
        && matches!(app_debug.as_deref(), Some("true" | "1"))
    {
        report.push(
            FixStatus::Manual,
            "APP_DEBUG",
            "APP_ENV=production with APP_DEBUG=true exposes debug details; set APP_DEBUG=false before deploying",
        );
    }
}

fn find_missing_env_entries(example_path: &Path, existing_keys: &BTreeSet<String>) -> Vec<(String, String)> {
    let Ok(content) = fs::read_to_string(example_path) else {
        return Vec::new();
    };
    let mut missing = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, _)) = trimmed.split_once('=') {
            let key = key.trim().trim_start_matches("export ").trim();
            if !key.is_empty() && !existing_keys.contains(key) {
                missing.push((key.to_owned(), line.to_owned()));
            }
        }
    }
    missing
}

fn check_frontend_project(root: &Path, report: &mut FixReport) {
    let package_json = root.join("package.json");
    if !package_json.exists() {
        return;
    }

    let node_modules = root.join("node_modules");
    if !node_modules.exists() {
        report.push(
            FixStatus::Manual,
            "node_modules",
            "node_modules is missing; run `npm install`",
        );
    } else if let Some(issue) = doctor::check_dir_writable(&node_modules) {
        report.push(
            FixStatus::Manual,
            "node_modules",
            format!("{issue} — fix with: sudo chown -R \"$(whoami):staff\" node_modules"),
        );
    } else {
        report.push(FixStatus::Ok, "node_modules", "present and writable");
    }

    if let Ok(pkg_text) = fs::read_to_string(&package_json) {
        let missing_scripts: Vec<&str> = ["dev", "build", "types:check", "check"]
            .into_iter()
            .filter(|name| !pkg_text.contains(&format!("\"{name}\"")))
            .collect();
        if missing_scripts.is_empty() {
            report.push(FixStatus::Ok, "package.json", "expected dev/build/types:check/check scripts present");
        } else {
            report.push(
                FixStatus::Manual,
                "package.json",
                format!(
                    "missing script(s): {} (required by `taoh dev`/`build`/`check`)",
                    missing_scripts.join(", ")
                ),
            );
        }

        // Taoh v0.3.0 UI kit dependencies check
        let mut missing_ui_deps = Vec::new();
        let data_table = root.join("resources/js/components/ui/DataTable.tsx");
        if data_table.exists()
            && fs::read_to_string(&data_table)
                .map(|s| s.contains("@tanstack/react-table"))
                .unwrap_or(false)
            && !pkg_text.contains("@tanstack/react-table")
        {
            missing_ui_deps.push("@tanstack/react-table");
        }

        let toast_container = root.join("resources/js/components/ui/ToastContainer.tsx");
        if toast_container.exists()
            && fs::read_to_string(&toast_container)
                .map(|s| s.contains("react-toastify"))
                .unwrap_or(false)
            && !pkg_text.contains("react-toastify")
        {
            missing_ui_deps.push("react-toastify");
        }

        if !missing_ui_deps.is_empty() {
            report.push(
                FixStatus::Manual,
                "package.json",
                format!(
                    "UI components import missing package(s); run: npm install {}",
                    missing_ui_deps.join(" ")
                ),
            );
        }
    }

    if !root.join("public/build/manifest.json").exists() {
        report.push(
            FixStatus::Manual,
            "public/build",
            "production build manifest missing; run `npm run build` or `taoh build` before serving production",
        );
    }
}

fn check_v03_migrations_and_config(root: &Path, report: &mut FixReport) {
    let migrations_dir = root.join("database/migrations");
    if migrations_dir.is_dir() {
        let has_base_audit = migrations_dir.join("0001_01_01_000006_create_audit_logs_table.rs").exists();
        let has_expanded_audit = migrations_dir.join("0001_01_01_000009_expand_audit_logs_table.rs").exists();
        if has_base_audit && !has_expanded_audit {
            report.push(
                FixStatus::Manual,
                "migrations",
                "Taoh v0.3.0 expands `audit_logs` (0001_01_01_000009_expand_audit_logs_table.rs); review starter migrations and run `taoh migrate`",
            );
        }

        let has_notification_bell = root.join("resources/js/components/NotificationBell.tsx").exists();
        let has_notif_migration = migrations_dir
            .join("0001_01_01_000008_create_auth_tokens_and_notifications_tables.rs")
            .exists();
        if has_notification_bell && !has_notif_migration {
            report.push(
                FixStatus::Manual,
                "migrations",
                "NotificationBell.tsx is present without 0001_01_01_000008_create_auth_tokens_and_notifications_tables.rs; add the migration and run `taoh migrate`",
            );
        }
    }

    let app_tsx = root.join("resources/js/app.tsx");
    if app_tsx.exists()
        && let Ok(content) = fs::read_to_string(&app_tsx)
        && !content.contains("taoh:restarted")
    {
        report.push(
            FixStatus::Manual,
            "resources/js",
            "resources/js/app.tsx is missing the `taoh:restarted` listener for seamless backend dev reloads",
        );
    }
}

fn print_fix_report(report: &FixReport, options: &FixOptions) {
    let mode_label = if options.check {
        " (check)"
    } else if options.dry_run {
        " (dry-run)"
    } else {
        ""
    };
    println!("Taoh Upgrade Fix{mode_label}\n");

    for item in &report.items {
        let tag = match item.status {
            FixStatus::Fixed => "[FIXED]    ",
            FixStatus::WouldFix => "[WOULD FIX]",
            FixStatus::Manual => "[MANUAL]   ",
            FixStatus::Ok => "[OK]       ",
        };
        println!("  {tag} {:<20} {}", item.area, item.message);
    }

    println!();
    if options.check || options.dry_run {
        println!(
            "Summary: {} fixable, {} manual review, {} ok (no files modified).",
            report.would_fix_count(),
            report.manual_count(),
            report.ok_count()
        );
    } else {
        println!(
            "Summary: {} auto-fixed, {} manual review, {} ok.",
            report.fixed_count(),
            report.manual_count(),
            report.ok_count()
        );
        if report.manual_count() > 0 {
            println!("Tip: run `taoh doctor` after completing manual steps to verify your environment.");
        }
    }
}

fn fetch_latest_release_tag(repo: &str) -> io::Result<String> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");

    #[cfg(unix)]
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: taoh-cli/{CURRENT_VERSION}"),
            &url,
        ])
        .output()?;

    #[cfg(windows)]
    let output = Command::new("pwsh")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "(Invoke-RestMethod -Uri '{url}' -Headers @{{ Accept = 'application/vnd.github+json'; 'User-Agent' = 'taoh-cli/{CURRENT_VERSION}' }} -TimeoutSec 10).tag_name"
            ),
        ])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(stderr.trim().to_owned()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    #[cfg(unix)]
    {
        extract_json_tag_name(&stdout)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing `tag_name` in release response"))
    }
    #[cfg(windows)]
    {
        let tag = stdout.trim();
        if tag.is_empty() {
            Err(io::Error::new(io::ErrorKind::InvalidData, "empty tag_name in release response"))
        } else {
            Ok(tag.to_owned())
        }
    }
}

fn run_installer(repo: &str, target_version: &str) -> ExitCode {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = env::temp_dir().join(format!("taoh-cli-upgrade-{label}-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn semver_parsing_and_ordering() {
        let v029 = SemVer::parse("v0.2.9").unwrap();
        let v0210 = SemVer::parse("0.2.10").unwrap();
        let v030_alpha = SemVer::parse("v0.3.0-alpha.2").unwrap();
        let v030_alpha10 = SemVer::parse("v0.3.0-alpha.10").unwrap();
        let v030 = SemVer::parse("v0.3.0+build.1").unwrap();

        assert!(v029 < v0210);
        assert!(v0210 < v030_alpha);
        assert!(v030_alpha < v030_alpha10);
        assert!(v030_alpha10 < v030);
        assert_eq!(v030.to_tag_string(), "v0.3.0");
        assert_eq!(v030.to_version_string(), "0.3.0");

        assert!(SemVer::parse("latest").is_none());
        assert!(SemVer::parse("main").is_none());
        assert!(SemVer::parse("1.2").is_none());
        assert!(SemVer::parse("1.2.3.4").is_none());
        assert!(SemVer::parse("1.2.3-").is_none());
    }

    #[test]
    fn version_comparison_and_normalization() {
        assert_eq!(compare_version_labels("0.2.11", "v0.3.0"), VersionRelation::UpgradeAvailable);
        assert_eq!(compare_version_labels("v0.3.0", "0.3.0"), VersionRelation::UpToDate);
        assert_eq!(compare_version_labels("v0.3.1", "v0.3.0"), VersionRelation::Downgrade);
        assert_eq!(compare_version_labels("v0.3.0", "latest"), VersionRelation::Unknown);
        assert_eq!(normalize_tag("0.3.0"), "v0.3.0");
        assert_eq!(normalize_tag("v0.3.0"), "v0.3.0");
        assert_eq!(normalize_tag("latest"), "latest");
    }

    #[test]
    fn extract_tag_name_from_github_release_json() {
        let payload = r#"{
            "url": "https://api.github.com/repos/barengs/taoh/releases/1",
            "tag_name": "v0.3.1",
            "name": "Taoh v0.3.1"
        }"#;
        assert_eq!(extract_json_tag_name(payload).as_deref(), Some("v0.3.1"));
        assert_eq!(extract_json_tag_name(r#"{"tag_name":"v0.4.0-rc.1"}"#).as_deref(), Some("v0.4.0-rc.1"));
        assert_eq!(extract_json_tag_name(r#"{"name":"no tag"}"#), None);
        assert_eq!(extract_json_tag_name(r#"{"tag_name":""}"#), None);
    }

    #[test]
    fn token_safety_validation() {
        assert!(is_safe_token("barengs/taoh", true));
        assert!(is_safe_token("v0.3.0-rc.1", false));
        assert!(!is_safe_token("barengs/taoh", false));
        assert!(!is_safe_token("v0.3.0; rm -rf /", false));
        assert!(!is_safe_token("v0.3.0$(id)", false));
        assert!(!is_safe_token("", false));
    }

    #[test]
    fn sync_cargo_toml_updates_only_pinned_taoh_crates() {
        let input = r#"[package]
name = "taoh-my-app"
version = "0.1.0"
rust-version = "1.99"

[dependencies]
taoh = { git = "https://github.com/barengs/taoh.git", tag = "v0.2.10", features = ["database-postgres"] }
taoh-http = "0.2.9"
taoh-core = { version = "0.2.11", features = ["serde"] }
taoh-local = { path = "../crates/taoh-local" }
taoh-nightly = { git = "https://github.com/barengs/taoh.git", branch = "main" }
serde = "1"
taohlike = "0.1.0"

[dependencies.taoh-cache]
git = "https://github.com/barengs/taoh.git"
tag = "v0.2.8" # pinned
"#;

        let res = sync_cargo_toml_content(input, "v0.3.0");
        assert_eq!(res.updated_deps.len(), 4);
        assert!(res.rewritten_content.contains("name = \"taoh-my-app\""));
        assert!(res.rewritten_content.contains("version = \"0.1.0\""));
        assert!(res.rewritten_content.contains("tag = \"v0.3.0\", features = [\"database-postgres\"]"));
        assert!(res.rewritten_content.contains("taoh-http = \"0.3.0\""));
        assert!(res.rewritten_content.contains("taoh-core = { version = \"0.3.0\", features = [\"serde\"] }"));
        assert!(res.rewritten_content.contains("taoh-local = { path = \"../crates/taoh-local\" }"));
        assert!(res.rewritten_content.contains("taoh-nightly = { git = \"https://github.com/barengs/taoh.git\", branch = \"main\" }"));
        assert!(res.rewritten_content.contains("serde = \"1\""));
        assert!(res.rewritten_content.contains("taohlike = \"0.1.0\""));
        assert!(res.rewritten_content.contains("tag = \"v0.3.0\" # pinned"));
        assert_eq!(res.skipped_deps.len(), 2);

        // Idempotency check
        let second = sync_cargo_toml_content(&res.rewritten_content, "v0.3.0");
        assert!(second.updated_deps.is_empty());
        assert_eq!(second.rewritten_content, res.rewritten_content);
    }

    #[test]
    fn upgrade_check_and_dry_run_do_not_invoke_installer_or_modify_files() {
        let dir = temp_dir("dryrun");
        let cargo = dir.join("Cargo.toml");
        let original = r#"[package]
name = "demo"
version = "0.1.0"

[dependencies]
taoh = { git = "https://github.com/barengs/taoh.git", tag = "v0.2.10" }
"#;
        fs::write(&cargo, original).unwrap();

        let installer_called = Cell::new(false);
        let opts = UpgradeOptions {
            version: None,
            check: true,
            dry_run: false,
            project: true,
            project_only: false,
        };
        let code = run_with_resolver(
            "barengs/taoh",
            "0.2.11",
            &dir,
            &opts,
            |_| Ok("v0.3.0".to_owned()),
            |_, _| {
                installer_called.set(true);
                ExitCode::SUCCESS
            },
        );
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(!installer_called.get());
        assert_eq!(fs::read_to_string(&cargo).unwrap(), original);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn upgrade_project_only_syncs_cargo_toml_without_installer() {
        let dir = temp_dir("project-only");
        let cargo = dir.join("Cargo.toml");
        fs::write(
            &cargo,
            r#"[package]
name = "demo"
version = "0.1.0"

[dependencies]
taoh = { git = "https://github.com/barengs/taoh.git", tag = "v0.2.10", features = ["database-postgres"] }
"#,
        )
        .unwrap();

        let installer_called = Cell::new(false);
        let opts = UpgradeOptions {
            version: Some("v0.3.0".to_owned()),
            check: false,
            dry_run: false,
            project: false,
            project_only: true,
        };
        let code = run_with_resolver(
            "barengs/taoh",
            "0.3.0",
            &dir,
            &opts,
            |_| Err(io::Error::other("should not be called")),
            |_, _| {
                installer_called.set(true);
                ExitCode::SUCCESS
            },
        );
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(!installer_called.get());
        let updated = fs::read_to_string(&cargo).unwrap();
        assert!(updated.contains("tag = \"v0.3.0\""));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn upgrade_skips_installer_when_already_up_to_date() {
        let dir = temp_dir("uptodate");
        let installer_called = Cell::new(false);
        let opts = UpgradeOptions::default();
        let code = run_with_resolver(
            "barengs/taoh",
            "0.3.0",
            &dir,
            &opts,
            |_| Ok("v0.3.0".to_owned()),
            |_, _| {
                installer_called.set(true);
                ExitCode::SUCCESS
            },
        );
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(!installer_called.get());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn upgrade_runs_installer_and_syncs_project_when_flag_set() {
        let dir = temp_dir("full-upgrade");
        let cargo = dir.join("Cargo.toml");
        fs::write(
            &cargo,
            r#"[package]
name = "demo"
version = "0.1.0"

[dependencies]
taoh = { git = "https://github.com/barengs/taoh.git", tag = "v0.2.10" }
"#,
        )
        .unwrap();

        let installer_called = Cell::new(false);
        let opts = UpgradeOptions {
            version: None,
            check: false,
            dry_run: false,
            project: true,
            project_only: false,
        };
        let code = run_with_resolver(
            "barengs/taoh",
            "0.2.11",
            &dir,
            &opts,
            |_| Ok("v0.3.0".to_owned()),
            |repo, ver| {
                assert_eq!(repo, "barengs/taoh");
                assert_eq!(ver, "v0.3.0");
                installer_called.set(true);
                ExitCode::SUCCESS
            },
        );
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(installer_called.get());
        assert!(fs::read_to_string(&cargo).unwrap().contains("tag = \"v0.3.0\""));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn upgrade_fix_dry_run_then_apply_is_safe_and_idempotent() {
        let dir = temp_dir("fix-idempotent");
        fs::create_dir_all(dir.join("public")).unwrap();
        fs::create_dir_all(dir.join("node_modules/.vite")).unwrap();
        fs::create_dir_all(dir.join("database/migrations")).unwrap();
        fs::create_dir_all(dir.join("resources/js/components/ui")).unwrap();

        fs::write(
            dir.join("Cargo.toml"),
            r#"[package]
name = "demo"
version = "0.1.0"
rust-version = "1.85"

[dependencies]
taoh = { git = "https://github.com/barengs/taoh.git", tag = "v0.2.10" }
taoh-http = { git = "https://github.com/barengs/taoh.git", tag = "v0.3.0" }
"#,
        )
        .unwrap();
        fs::write(dir.join("public/hot"), "http://localhost:5173").unwrap();
        fs::write(dir.join("node_modules/.vite/cache.json"), "{}").unwrap();
        fs::write(
            dir.join(".env.example"),
            "APP_NAME=Taoh\nAPP_ENV=local\nAPP_KEY=\nAPP_DEBUG=true\nAUDIT_LOG_RETENTION_DAYS=30\n",
        )
        .unwrap();
        fs::write(
            dir.join(".env"),
            "APP_NAME=MyCustomApp\nAPP_ENV=production\nAPP_KEY=secret-kept\nAPP_DEBUG=true\n",
        )
        .unwrap();
        fs::write(dir.join("package.json"), r#"{"scripts":{"dev":"vp dev"}}"#).unwrap();
        fs::write(
            dir.join("resources/js/components/ui/DataTable.tsx"),
            "import { useReactTable } from '@tanstack/react-table';",
        )
        .unwrap();
        fs::write(
            dir.join("database/migrations/0001_01_01_000006_create_audit_logs_table.rs"),
            "// old migration",
        )
        .unwrap();
        fs::write(dir.join("resources/js/app.tsx"), "console.log('app');").unwrap();

        // 1. Check/dry-run leaves everything intact
        let check_report = run_fix_in(
            &dir,
            "0.3.0",
            &FixOptions {
                check: true,
                dry_run: false,
                version: None,
            },
        );
        assert!(check_report.would_fix_count() >= 4);
        assert_eq!(check_report.fixed_count(), 0);
        assert!(dir.join("public/hot").exists());
        assert!(dir.join("node_modules/.vite").exists());
        assert!(fs::read_to_string(dir.join("Cargo.toml")).unwrap().contains("tag = \"v0.2.10\""));
        assert!(!fs::read_to_string(dir.join(".env")).unwrap().contains("AUDIT_LOG_RETENTION_DAYS"));

        // 2. Apply repairs
        let fix_report = run_fix_in(&dir, "0.3.0", &FixOptions::default());
        assert!(fix_report.fixed_count() >= 4);
        assert!(!dir.join("public/hot").exists());
        assert!(!dir.join("node_modules/.vite").exists());

        let cargo_after = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        assert!(cargo_after.contains("taoh = { git = \"https://github.com/barengs/taoh.git\", tag = \"v0.3.0\" }"));
        assert!(cargo_after.contains("taoh-http = { git = \"https://github.com/barengs/taoh.git\", tag = \"v0.3.0\" }"));

        let env_after = fs::read_to_string(dir.join(".env")).unwrap();
        assert!(env_after.contains("APP_NAME=MyCustomApp"));
        assert!(env_after.contains("APP_KEY=secret-kept"));
        assert!(env_after.contains("AUDIT_LOG_RETENTION_DAYS=30"));

        // Manual advisories reported accurately
        let manual_areas: Vec<&str> = fix_report
            .items
            .iter()
            .filter(|i| i.status == FixStatus::Manual)
            .map(|i| i.area.as_str())
            .collect();
        assert!(manual_areas.contains(&"rust-version"));
        assert!(manual_areas.contains(&"APP_DEBUG"));
        assert!(manual_areas.contains(&"package.json"));
        assert!(manual_areas.contains(&"migrations"));
        assert!(manual_areas.contains(&"resources/js"));

        // 3. Running fix a second time performs zero further auto-fixes
        let second_report = run_fix_in(&dir, "0.3.0", &FixOptions::default());
        assert_eq!(second_report.fixed_count(), 0);
        assert_eq!(fs::read_to_string(dir.join(".env")).unwrap(), env_after);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn upgrade_fix_creates_missing_env_from_example() {
        let dir = temp_dir("fix-env-create");
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        fs::write(dir.join(".env.example"), "APP_NAME=Taoh\nAPP_KEY=\n").unwrap();

        let report = run_fix_in(&dir, "0.3.0", &FixOptions::default());
        assert!(report.fixed_count() >= 1);
        assert!(dir.join(".env").exists());
        assert!(
            report
                .items
                .iter()
                .any(|i| i.status == FixStatus::Manual && i.area == "APP_KEY")
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
