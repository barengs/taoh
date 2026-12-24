use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
struct StructDef {
    name: String,
    source_file: String,
    camel_case: bool,
    fields: Vec<FieldDef>,
}

#[derive(Debug, Clone)]
struct FieldDef {
    name: String,
    ts_type: String,
    optional: bool,
}

pub fn generate_types(out_path: &Path) -> io::Result<String> {
    generate_types_in(Path::new("."), out_path)
}

pub fn generate_types_in(root: &Path, out_path: &Path) -> io::Result<String> {
    let src_dir = root.join("src");
    if !src_dir.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("source directory `{}` not found (run from a Taoh project root)", src_dir.display()),
        ));
    }

    let mut rs_files = Vec::new();
    collect_rs_files(&src_dir, &mut rs_files)?;
    rs_files.sort();

    let mut structs = Vec::new();
    for file in &rs_files {
        let rel = file
            .strip_prefix(root)
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read_to_string(file)?;
        structs.extend(parse_exportable_structs(&content, &rel));
    }

    let rendered = render_typescript(&structs);
    let dest = if out_path.is_absolute() {
        out_path.to_path_buf()
    } else {
        root.join(out_path)
    };
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&dest, rendered)?;

    Ok(format!(
        "Generated {} TypeScript interface(s) at {}",
        structs.len(),
        dest.display()
    ))
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_rs_files(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn parse_exportable_structs(source: &str, rel_path: &str) -> Vec<StructDef> {
    let lines: Vec<&str> = source.lines().collect();
    let mut results = Vec::new();
    let mut idx = 0;

    while idx < lines.len() {
        let trimmed = lines[idx].trim();
        if trimmed.starts_with("#[") {
            let mut attrs = Vec::new();
            while idx < lines.len() && (lines[idx].trim().starts_with("#[") || lines[idx].trim().starts_with("///") || lines[idx].trim().is_empty()) {
                attrs.push(lines[idx].trim());
                idx += 1;
            }
            if idx >= lines.len() {
                break;
            }
            let header = lines[idx].trim();
            let attr_blob = attrs.join(" ");
            let is_exportable = attr_blob.contains("Serialize")
                || attr_blob.contains("taoh::input")
                || attr_blob.contains("taoh::query")
                || attr_blob.contains("#[model");
            let camel_case = attr_blob.contains("rename_all = \"camelCase\"");

            if is_exportable && let Some(struct_name) = extract_struct_name(header) {
                idx += 1;
                let mut fields = Vec::new();
                let mut field_attrs = Vec::new();
                while idx < lines.len() {
                    let fline = lines[idx].trim();
                    if fline.starts_with('}') {
                        break;
                    }
                    if fline.starts_with("#[") {
                        field_attrs.push(fline);
                        idx += 1;
                        continue;
                    }
                    if fline.is_empty() || fline.starts_with("//") {
                        idx += 1;
                        continue;
                    }
                    let fattr_blob = field_attrs.join(" ");
                    field_attrs.clear();

                    if !fattr_blob.contains("serde(skip)")
                        && let Some((raw_name, raw_ty)) = parse_struct_field(fline)
                    {
                        let (ts_type, is_opt) = rust_type_to_ts(&raw_ty);
                        let optional = is_opt || fattr_blob.contains("serde(default)");
                        let ts_name = if camel_case {
                            to_camel_case(&raw_name)
                        } else {
                            raw_name
                        };
                        fields.push(FieldDef {
                            name: ts_name,
                            ts_type,
                            optional,
                        });
                    }
                    idx += 1;
                }
                if !fields.is_empty() {
                    results.push(StructDef {
                        name: struct_name,
                        source_file: rel_path.to_owned(),
                        camel_case,
                        fields,
                    });
                }
            }
        }
        idx += 1;
    }

    results
}

fn extract_struct_name(header: &str) -> Option<String> {
    let rest = header
        .strip_prefix("pub struct ")
        .or_else(|| header.strip_prefix("pub(crate) struct "))
        .or_else(|| header.strip_prefix("struct "))?;
    if !header.contains('{') {
        return None;
    }
    let name: String = rest
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

fn parse_struct_field(line: &str) -> Option<(String, String)> {
    let rest = line
        .strip_prefix("pub ")
        .or_else(|| line.strip_prefix("pub(crate) "))
        .unwrap_or(line);
    let (name, ty) = rest.split_once(':')?;
    let name = name.trim();
    if !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') || name.is_empty() {
        return None;
    }
    let ty = ty.trim().trim_end_matches(',').trim();
    if ty.is_empty() {
        return None;
    }
    Some((name.to_owned(), ty.to_owned()))
}

fn rust_type_to_ts(raw: &str) -> (String, bool) {
    let ty = raw.trim();
    if let Some(inner) = strip_generic(ty, "Option") {
        let (inner_ts, _) = rust_type_to_ts(inner);
        return (format!("{inner_ts} | null"), true);
    }
    if let Some(inner) = strip_generic(ty, "Vec") {
        let (inner_ts, _) = rust_type_to_ts(inner);
        let wrapped = if inner_ts.contains('|') {
            format!("({inner_ts})[]")
        } else {
            format!("{inner_ts}[]")
        };
        return (wrapped, false);
    }

    let simple = ty.rsplit("::").next().unwrap_or(ty).trim();
    let mapped = match simple {
        "String" | "&'static str" | "&str" | "str" | "Password" | "Timestamp" | "Date" | "DateTime" | "Uuid" => {
            "string".to_owned()
        }
        "bool" => "boolean".to_owned(),
        "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "f32"
        | "f64" => "number".to_owned(),
        "Value" => "unknown".to_owned(),
        "PluginMeta" => "PluginMeta".to_owned(),
        other if other.chars().next().is_some_and(|c| c.is_ascii_uppercase()) => other.to_owned(),
        _ => "unknown".to_owned(),
    };
    (mapped, false)
}

fn strip_generic<'a>(ty: &'a str, wrapper: &str) -> Option<&'a str> {
    let prefix = format!("{wrapper}<");
    let rest = ty.strip_prefix(&prefix)?;
    rest.strip_suffix('>')
}

fn to_camel_case(snake: &str) -> String {
    let mut out = String::new();
    let mut upper_next = false;
    for ch in snake.chars() {
        if ch == '_' {
            upper_next = true;
        } else if upper_next {
            out.push(ch.to_ascii_uppercase());
            upper_next = false;
        } else {
            out.push(ch);
        }
    }
    out
}

fn render_typescript(structs: &[StructDef]) -> String {
    let mut out = String::from(
        "// Auto-generated by `taoh types:generate` — do not edit manually.\n\
         // Re-run `taoh types:generate` after changing Rust models, inputs, or response structs.\n\n",
    );

    let needs_plugin_meta = structs
        .iter()
        .any(|s| s.fields.iter().any(|f| f.ts_type.contains("PluginMeta")))
        && !structs.iter().any(|s| s.name == "PluginMeta");
    if needs_plugin_meta {
        out.push_str(
            "export interface PluginMeta {\n\
             \x20   id: string;\n\
             \x20   name: string;\n\
             \x20   version: string;\n\
             \x20   description: string;\n\
             }\n\n",
        );
    }

    for def in structs {
        let mode = if def.camel_case { "camelCase" } else { "snake_case" };
        out.push_str(&format!("/** Source: `{}` ({mode}) */\n", def.source_file));
        out.push_str(&format!("export interface {} {{\n", def.name));
        for field in &def.fields {
            let opt = if field.optional { "?" } else { "" };
            out.push_str(&format!("    {}{opt}: {};\n", field.name, field.ts_type));
        }
        out.push_str("}\n\n");
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_typescript_interfaces_from_rust_structs() {
        let dir = std::env::temp_dir().join(format!("taoh-typegen-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src/http/handlers")).unwrap();
        fs::write(
            dir.join("src/http/handlers/sample.rs"),
            r#"
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleResponse {
    pub user_id: u64,
    pub display_name: String,
    pub status: Option<String>,
    #[serde(skip)]
    pub secret_token: String,
}

#[taoh::input]
#[validate(anyone)]
pub struct SampleInput {
    pub email: String,
    #[serde(default)]
    pub remember: bool,
}
"#,
        )
        .unwrap();

        let out_file = PathBuf::from("resources/js/types/generated.ts");
        let summary = generate_types_in(&dir, &out_file).unwrap();
        assert!(summary.contains("2 TypeScript interface(s)"));

        let ts = fs::read_to_string(dir.join(&out_file)).unwrap();
        assert!(ts.contains("export interface SampleResponse"));
        assert!(ts.contains("userId: number;"));
        assert!(ts.contains("displayName: string;"));
        assert!(ts.contains("status?: string | null;"));
        assert!(!ts.contains("secretToken"));
        assert!(ts.contains("export interface SampleInput"));
        assert!(ts.contains("remember?: boolean;"));

        let _ = fs::remove_dir_all(&dir);
    }
}
