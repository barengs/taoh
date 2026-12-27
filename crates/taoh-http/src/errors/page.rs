use std::borrow::Cow;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use http::StatusCode;
use serde::Serialize;
use serde_json::{Value, json};
use taoh_core::errors::{SqlErrorInfo, extract_sql_error};

use super::panic::Panic;
use crate::error::{Error, ErrorInternals as _};
use crate::html::escape;
use crate::http::Request;

const STYLE: &str = include_str!("page.css");
const MAX_STACK_FRAMES: usize = 30;

#[derive(Debug, Serialize)]
struct SourceLine {
    number: usize,
    code: String,
    current: bool,
}

#[derive(Debug, Serialize)]
struct SourceSnippet {
    title: String,
    file: String,
    line: Option<usize>,
    language: &'static str,
    lines: Vec<SourceLine>,
}

#[derive(Debug, Serialize)]
struct StackFramePayload {
    function: Option<String>,
    file: Option<String>,
    line: Option<u32>,
    column: Option<u32>,
    in_app: bool,
}

pub(super) fn simple(status: StatusCode, message: &str) -> String {
    let reason = crate::error::reason(status);

    format!(
        r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>{code} {reason}</title><style{nonce}>body{{margin:0}}{STYLE}</style></head><body><div class="taoh-error"><div class="center"><strong>{code}</strong><span>{shown}</span></div></div></body></html>"#,
        code = status.as_u16(),
        reason = escape(reason),
        shown = escape(message),
        nonce = nonce_attribute(),
    )
}

pub(super) fn debug_json(error: &Error, status: StatusCode, request: &Request, message: &str) -> Value {
    let base_path = &crate::config().app.base_path;
    let source = primary_source_snippet(error, base_path);
    let template = template_source_snippet(error);
    let sql = extract_sql_error(error);
    let frames = collect_frames(error);
    let causes: Vec<String> = error.chain().skip(1).map(crate::error::message).collect();

    let mut body = json!({
        "message": message,
        "status": status.as_u16(),
        "error": error.type_name(),
        "method": request.method().as_str(),
        "url": request.full_url(),
        "causes": causes,
    });

    if let Some((file, line)) = super::origin(error) {
        body["file"] = Value::from(file);
        body["line"] = Value::from(line);
    } else if let Some(ref snippet) = source {
        body["file"] = Value::from(snippet.file.as_str());
        if let Some(line) = snippet.line {
            body["line"] = Value::from(line);
        }
    }

    if let Some(route) = request.current_route() {
        body["route"] = json!({
            "handler": route.handler(),
            "uri": route.uri(),
            "params": route.params(),
        });
    }

    if let Some(snippet) = source {
        body["source"] = serde_json::to_value(snippet).unwrap_or(Value::Null);
    }

    if let Some(snippet) = template {
        body["template"] = serde_json::to_value(snippet).unwrap_or(Value::Null);
    }

    if let Some(sql_info) = sql {
        body["sql"] = serde_json::to_value(sql_info).unwrap_or(Value::Null);
    }

    if !frames.is_empty() {
        body["frames"] = serde_json::to_value(frames).unwrap_or(Value::Null);
    }

    body
}

pub(super) fn debug(error: &Error, status: StatusCode, request: &Request) -> String {
    let base_path = &crate::config().app.base_path;
    let location = error.location().map(ToString::to_string).unwrap_or_default();
    let raw_message = error.to_string();
    let message = escape(&raw_message);
    let sql = extract_sql_error(error);
    let source = primary_source_snippet(error, base_path);
    let template = template_source_snippet(error);
    let frames = collect_frames(error);
    let markdown = build_markdown_report(
        error,
        status,
        request,
        &raw_message,
        sql.as_ref(),
        source.as_ref(),
        &frames,
    );

    format!(
        include_str!("renderer/page.html"),
        title = message,
        upstream_style = include_str!("renderer/dist/styles.css"),
        style = STYLE,
        script = include_str!("renderer/dist/scripts.js"),
        status_title = crate::error::reason(status),
        error_type = escape(error.type_name()),
        location = escape(&location),
        message = message,
        version = env!("CARGO_PKG_VERSION"),
        status = status.as_u16(),
        method = escape(request.method().as_str()),
        url = escape(&request.full_url()),
        diagnostics = diagnostics(error, sql.as_ref(), source.as_ref(), template.as_ref(), &frames),
        context = request_context(request),
        markdown_report = escape(&markdown),
        nonce = nonce_attribute(),
    )
}

/// The request's Content Security Policy nonce as an attribute for the page's inline tags, so a
/// strict policy doesn't block them.
fn nonce_attribute() -> String {
    crate::view::current_csp_nonce()
        .map(|nonce| format!(r#" nonce="{}""#, escape(&nonce)))
        .unwrap_or_default()
}

fn primary_source_snippet(error: &Error, base_path: &Path) -> Option<SourceSnippet> {
    // A panic's own location is where it happened, which its backtrace only leads to...
    let frame = (!error.is::<Panic>())
        .then(|| application_frame(error, base_path))
        .flatten()
        .map(|(path, line, source)| ("Application frame", path.display().to_string(), line, Some(source)))
        .or_else(|| {
            let (file, line) = super::origin(error)?;
            let title = if error.is::<Panic>() {
                "Panic location"
            } else {
                "Caller location"
            };
            Some((title, file.to_owned(), line, read_source_file(base_path, file)))
        });

    let (title, path, line, source) = frame?;
    let line_num = line as usize;
    let lines = source
        .as_deref()
        .map(|content| extract_source_lines(content, line_num))
        .unwrap_or_default();

    Some(SourceSnippet {
        title: title.to_owned(),
        file: path,
        line: Some(line_num),
        language: "rust",
        lines,
    })
}

fn template_source_snippet(error: &Error) -> Option<SourceSnippet> {
    let template = error.downcast_ref::<crate::view::TemplateError>()?;
    let contents = template
        .file_contents()
        .map(Cow::Borrowed)
        .or_else(|| read(template.path()).map(Cow::Owned));
    let lines = template
        .line_number()
        .zip(contents.as_deref())
        .map(|(line, content)| extract_source_lines(content, line))
        .unwrap_or_default();

    Some(SourceSnippet {
        title: "Template".to_owned(),
        file: template.path().display().to_string(),
        line: template.line_number(),
        language: "text",
        lines,
    })
}

fn extract_source_lines(source: &str, focus_line: usize) -> Vec<SourceLine> {
    let total = source.lines().count();
    if focus_line == 0 || focus_line > total {
        return Vec::new();
    }

    let first = focus_line.saturating_sub(5).max(1);
    let last = first + 16;

    source
        .lines()
        .enumerate()
        .map(|(index, text)| (index + 1, text))
        .filter(|(number, _)| *number >= first && *number <= last)
        .map(|(number, text)| SourceLine {
            number,
            code: text.to_owned(),
            current: number == focus_line,
        })
        .collect()
}

fn collect_frames(error: &Error) -> Vec<StackFramePayload> {
    let Some(frames) = error.captured_frames() else {
        return Vec::new();
    };

    frames
        .iter()
        .take(MAX_STACK_FRAMES)
        .map(|frame| StackFramePayload {
            function: frame.function.clone(),
            file: frame.file.clone(),
            line: frame.line,
            column: frame.column,
            in_app: frame.in_app,
        })
        .collect()
}

fn diagnostics(
    error: &Error,
    sql: Option<&SqlErrorInfo>,
    source: Option<&SourceSnippet>,
    template: Option<&SourceSnippet>,
    frames: &[StackFramePayload],
) -> String {
    let mut diagnostics = String::new();

    if let Some(sql_info) = sql {
        diagnostics.push_str(&sql_panel(sql_info));
    }

    if let Some(snippet) = source {
        diagnostics.push_str(&source_panel(snippet));
    }

    if let Some(snippet) = template {
        diagnostics.push_str(&source_panel(snippet));
    }

    if !frames.is_empty() {
        diagnostics.push_str(&stack_trace_panel(frames));
    }

    let mut causes = error.chain().skip(1).peekable();
    if causes.peek().is_some() {
        diagnostics.push_str(r#"<div class="flex flex-col gap-3"><h2 class="text-lg font-semibold">Caused by</h2><ol class="causes font-mono text-sm">"#);
        for cause in causes {
            let _ = write!(diagnostics, "<li>{}</li>", escape(&crate::error::message(cause)));
        }
        diagnostics.push_str("</ol></div>");
    }

    diagnostics
}

fn sql_panel(sql: &SqlErrorInfo) -> String {
    let mut panel = String::from(
        r#"<div class="flex flex-col gap-3"><h2 class="text-lg font-semibold">SQL &amp; Database Error</h2><div class="sql-panel rounded-lg border border-neutral-200 dark:border-white/10 overflow-hidden shadow-xs">"#,
    );

    panel.push_str(r#"<div class="sql-meta flex flex-wrap items-center gap-2 bg-white dark:bg-white/3 font-mono text-xs">"#);
    if !sql.driver.is_empty() {
        let _ = write!(
            panel,
            r#"<span class="sql-pill sql-pill-driver">{}</span>"#,
            escape(&sql.driver)
        );
    }
    if !sql.connection.is_empty() {
        let _ = write!(
            panel,
            r#"<span class="sql-pill">conn: {}</span>"#,
            escape(&sql.connection)
        );
    }
    if let Some(code) = &sql.code {
        let _ = write!(panel, r#"<span class="sql-pill sql-pill-code">code: {}</span>"#, escape(code));
    }
    if let Some(kind) = &sql.kind {
        let _ = write!(panel, r#"<span class="sql-pill">{}</span>"#, escape(kind));
    }
    if let Some(constraint) = &sql.constraint {
        let _ = write!(
            panel,
            r#"<span class="sql-pill">constraint: {}</span>"#,
            escape(constraint)
        );
    }
    if let Some(elapsed_us) = sql.elapsed_us {
        let elapsed_ms = f64::from(u32::try_from(elapsed_us).unwrap_or(u32::MAX)) / 1000.0;
        let _ = write!(panel, r#"<span class="sql-pill">{elapsed_ms:.2} ms</span>"#);
    }
    panel.push_str("</div>");

    let _ = write!(
        panel,
        r#"<div class="sql-reason text-sm font-medium">{}</div>"#,
        escape(&sql.reason)
    );

    if !sql.sql.is_empty() {
        let _ = write!(
            panel,
            r#"<div class="sql-code font-mono text-sm"><pre><code>{}</code></pre></div>"#,
            escape(&sql.sql)
        );
    }

    if !sql.bindings.is_empty() {
        panel.push_str(r#"<div class="sql-bindings font-mono text-xs"><strong>Bindings:</strong> "#);
        for (idx, binding) in sql.bindings.iter().enumerate() {
            if idx > 0 {
                panel.push_str(", ");
            }
            match &binding.value {
                Some(val) => {
                    let _ = write!(
                        panel,
                        "<span>${} = {} <em>({})</em></span>",
                        idx + 1,
                        escape(val),
                        escape(&binding.type_name)
                    );
                }
                None => {
                    let _ = write!(
                        panel,
                        "<span>${} <em>({}, redacted)</em></span>",
                        idx + 1,
                        escape(&binding.type_name)
                    );
                }
            }
        }
        panel.push_str("</div>");
    }

    if let Some(hint) = &sql.hint {
        let _ = write!(
            panel,
            r#"<div class="sql-hint text-sm"><strong>Saran Perbaikan:</strong> {}</div>"#,
            escape(hint)
        );
    }

    panel.push_str("</div></div>");
    panel
}

fn stack_trace_panel(frames: &[StackFramePayload]) -> String {
    let app_count = frames.iter().filter(|f| f.in_app).count();
    let open_attr = if app_count > 0 { " open" } else { "" };

    let mut panel = format!(
        r#"<div class="flex flex-col gap-3"><h2 class="text-lg font-semibold">Stack Trace</h2><details{open_attr} class="source-panel rounded-lg border border-neutral-200 dark:border-white/10 overflow-hidden shadow-xs"><summary class="flex items-center gap-3 bg-white dark:bg-white/3 font-mono text-xs"><span class="source-dot bg-rose-500" aria-hidden="true"></span><span>{} frames ({app_count} app)</span></summary><ol class="stack-list font-mono text-xs">"#,
        frames.len(),
    );

    for frame in frames {
        let class = if frame.in_app { "stack-frame in-app" } else { "stack-frame" };
        let badge = if frame.in_app {
            r#"<span class="stack-badge stack-badge-app">APP</span>"#
        } else {
            r#"<span class="stack-badge">VENDOR</span>"#
        };
        let func = frame.function.as_deref().unwrap_or("<unknown>");
        let loc = match (&frame.file, frame.line) {
            (Some(file), Some(line)) => format!("{file}:{line}"),
            (Some(file), None) => file.clone(),
            _ => String::new(),
        };
        let _ = write!(
            panel,
            r#"<li class="{class}">{badge}<div class="stack-frame-body"><div class="stack-fn">{}</div>"#,
            escape(func),
        );
        if !loc.is_empty() {
            let _ = write!(panel, r#"<div class="stack-loc">{}</div>"#, escape(&loc));
        }
        panel.push_str("</div></li>");
    }

    panel.push_str("</ol></details></div>");
    panel
}

fn request_context(request: &Request) -> String {
    let headers: Vec<(&str, String)> = request
        .headers()
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "cookie" | "authorization" | "proxy-authorization"))
        .map(|(name, value)| (name.as_str(), String::from_utf8_lossy(value.as_bytes()).into_owned()))
        .collect();
    let mut context = rows("Headers", &headers);

    if let Some(route) = request.current_route() {
        context.push_str(&rows(
            "Routing",
            &[("Handler", route.handler().to_owned()), ("URI", route.uri().to_owned())],
        ));
        if !route.params().is_empty() {
            let params: Vec<_> = route
                .params()
                .iter()
                .map(|(key, value)| (key.as_str(), value.clone()))
                .collect();
            context.push_str(&rows("Routing parameters", &params));
        }
    }

    context
}

/// The first frame of the backtrace in the application's own code, with the file's source.
fn application_frame(error: &Error, base_path: &Path) -> Option<(PathBuf, u32, String)> {
    let base = base_path.canonicalize().ok()?;

    for frame in error.captured_frames()? {
        if !frame.in_app {
            continue;
        }
        let (Some(file), Some(line)) = (frame.file.as_deref(), frame.line) else {
            continue;
        };
        let Ok(path) = base.join(file).canonicalize() else {
            continue;
        };
        let Ok(relative) = path.strip_prefix(&base) else {
            continue;
        };
        if relative.starts_with("vendor") || relative.starts_with("target") {
            continue;
        }
        if let Some(source) = read(&path).filter(|source| line > 0 && line as usize <= source.lines().count()) {
            return Some((relative.to_path_buf(), line, source));
        }
    }

    None
}

fn read(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn read_source_file(base_path: &Path, file: &str) -> Option<String> {
    read(&base_path.join(file))
        .or_else(|| base_path.parent().and_then(|parent| read(&parent.join(file))))
        .or_else(|| {
            let path = Path::new(file);
            path.is_absolute().then(|| read(path)).flatten()
        })
}

fn source_panel(snippet: &SourceSnippet) -> String {
    let location = snippet
        .line
        .map_or_else(|| snippet.file.clone(), |line| format!("{}:{line}", snippet.file));
    let mut panel = format!(
        r#"<div class="flex flex-col gap-3"><h2 class="text-lg font-semibold">{}</h2><details open class="source-panel rounded-lg border border-neutral-200 dark:border-white/10 overflow-hidden shadow-xs"><summary class="flex items-center gap-3 bg-white dark:bg-white/3 font-mono text-xs"><span class="source-dot bg-rose-500" aria-hidden="true"></span><span>{}</span></summary>"#,
        escape(&snippet.title),
        escape(&location),
    );
    if snippet.lines.is_empty() {
        panel.push_str(
            r#"<p class="source-unavailable text-sm text-neutral-500 dark:text-neutral-400">Source unavailable.</p>"#,
        );
    } else {
        let _ = write!(
            panel,
            r#"<div data-language="{}" class="source-code text-sm bg-neutral-50 border-t border-neutral-100 dark:bg-neutral-900 dark:border-white/10"><pre><code>"#,
            escape(snippet.language)
        );
        for line in &snippet.lines {
            let current = if line.current { r#" aria-current="true""# } else { "" };
            let _ = write!(
                panel,
                "<span class=\"source-line\"{current}><span class=\"line-number\">{}</span>{}</span>",
                line.number,
                escape(&line.code),
            );
        }
        panel.push_str("</code></pre></div>");
    }
    panel.push_str("</details></div>");
    panel
}

fn rows(title: &str, rows: &[(&str, String)]) -> String {
    let mut section = format!(
        r#"<div class="flex flex-col gap-3"><h2 class="text-lg font-semibold text-neutral-900 dark:text-white">{}</h2><dl>"#,
        escape(title),
    );
    for (key, value) in rows {
        let _ = write!(
            section,
            r#"<div class="context-row flex items-baseline gap-2 text-sm font-mono"><dt class="uppercase text-neutral-500 dark:text-neutral-400">{}</dt><div class="context-rule grow border-b-2 border-dotted border-neutral-300 dark:border-white/20" aria-hidden="true"></div><dd class="text-neutral-900 dark:text-white">{}</dd></div>"#,
            escape(key),
            escape(value),
        );
    }
    section.push_str("</dl></div>");
    section
}

fn build_markdown_report(
    error: &Error,
    status: StatusCode,
    request: &Request,
    message: &str,
    sql: Option<&SqlErrorInfo>,
    source: Option<&SourceSnippet>,
    frames: &[StackFramePayload],
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "## Taoh Backend Error ({})", status.as_u16());
    let _ = writeln!(out, "- **Type**: `{}`", error.type_name());
    let _ = writeln!(out, "- **Message**: {message}");
    let _ = writeln!(out, "- **Request**: `{} {}`", request.method().as_str(), request.full_url());
    if let Some(route) = request.current_route() {
        let _ = writeln!(out, "- **Handler**: `{}` (`{}`)", route.handler(), route.uri());
    }

    if let Some(sql_info) = sql {
        out.push_str("\n### SQL & Database Error\n");
        let _ = writeln!(out, "- **Reason**: {}", sql_info.reason);
        if !sql_info.driver.is_empty() {
            let _ = writeln!(
                out,
                "- **Driver / Connection**: {} / {}",
                sql_info.driver, sql_info.connection
            );
        }
        if let Some(code) = &sql_info.code {
            let _ = writeln!(out, "- **Code**: `{code}`");
        }
        if let Some(constraint) = &sql_info.constraint {
            let _ = writeln!(out, "- **Constraint**: `{constraint}`");
        }
        if !sql_info.sql.is_empty() {
            let _ = writeln!(out, "\n```sql\n{}\n```", sql_info.sql);
        }
        if let Some(hint) = &sql_info.hint {
            let _ = writeln!(out, "\n> **Hint**: {hint}");
        }
    }

    if let Some(snippet) = source {
        let loc = snippet
            .line
            .map_or_else(|| snippet.file.clone(), |l| format!("{}:{l}", snippet.file));
        let _ = writeln!(out, "\n### Source (`{loc}`)");
        if !snippet.lines.is_empty() {
            let _ = writeln!(out, "```{}", snippet.language);
            for line in &snippet.lines {
                let marker = if line.current { ">" } else { " " };
                let _ = writeln!(out, "{marker} {:>4} | {}", line.number, line.code);
            }
            out.push_str("```\n");
        }
    }

    if !frames.is_empty() {
        out.push_str("\n### Stack Trace\n");
        for frame in frames.iter().take(12) {
            let tag = if frame.in_app { "[APP]" } else { "[VENDOR]" };
            let func = frame.function.as_deref().unwrap_or("<unknown>");
            let loc = match (&frame.file, frame.line) {
                (Some(f), Some(l)) => format!(" ({f}:{l})"),
                (Some(f), None) => format!(" ({f})"),
                _ => String::new(),
            };
            let _ = writeln!(out, "- {tag} `{func}`{loc}");
        }
    }

    out
}
