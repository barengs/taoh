use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn make_crud(name: &str) -> io::Result<String> {
    make_crud_in(Path::new("."), name)
}

pub fn make_crud_in(root: &Path, name: &str) -> io::Result<String> {
    validate_identifier(name)?;

    let struct_name = to_pascal_case(name);
    let module_name = to_snake_case(name);
    let table_name = pluralize(&module_name);
    let slice_name = format!("{module_name}Slice");
    let page_name = format!("{struct_name}Page");

    let mut summary = String::new();
    summary.push_str(&make_model_in(root, name, true, true, true, true)?);
    summary.push('\n');
    summary.push_str(&make_handler_in(root, &table_name)?);

    // Redux Toolkit slice
    let slices_dir = root.join("resources/js/store/slices");
    fs::create_dir_all(&slices_dir)?;
    let slice_path = slices_dir.join(format!("{slice_name}.ts"));
    if !slice_path.exists() {
        let slice_src = format!(
            r#"import {{ createAsyncThunk, createSlice }} from '@reduxjs/toolkit';

import {{ apiRequest }} from '@/services/api';

export interface {struct_name}Record {{
    id: number;
    name: string;
}}

export interface {struct_name}State {{
    items: {struct_name}Record[];
    status: 'idle' | 'loading' | 'succeeded' | 'failed';
    error: string | null;
}}

const initialState: {struct_name}State = {{
    items: [],
    status: 'idle',
    error: null,
}};

export const fetch{struct_name}s = createAsyncThunk<{struct_name}Record[]>('{table_name}/fetchAll', async () => {{
    const res = await apiRequest<{{ data: {struct_name}Record[] }}>('/api/{table_name}');
    return res.data;
}});

const {slice_name} = createSlice({{
    name: '{table_name}',
    initialState,
    reducers: {{}},
    extraReducers: (builder) => {{
        builder
            .addCase(fetch{struct_name}s.pending, (state) => {{
                state.status = 'loading';
                state.error = null;
            }})
            .addCase(fetch{struct_name}s.fulfilled, (state, action) => {{
                state.items = action.payload;
                state.status = 'succeeded';
            }})
            .addCase(fetch{struct_name}s.rejected, (state, action) => {{
                state.status = 'failed';
                state.error = action.error.message ?? 'Failed to load {table_name}.';
            }});
    }},
}});

export default {slice_name}.reducer;
"#
        );
        fs::write(&slice_path, slice_src)?;
        summary.push_str(&format!("\nCreated Redux slice at {}", slice_path.display()));
    }

    // React CRUD page (uses default TanStack Table DataTable + react-toastify)
    let pages_dir = root.join("resources/js/pages");
    fs::create_dir_all(&pages_dir)?;
    let page_path = pages_dir.join(format!("{page_name}.tsx"));
    if !page_path.exists() {
        let page_src = format!(
            r#"import {{ useEffect, useMemo, useState }} from 'react';
import {{ toast }} from 'react-toastify';

import {{ DataTable, type DataTableColumnDef }} from '@/components/ui/DataTable';
import {{ apiRequest }} from '@/services/api';

interface {struct_name}Item {{
    id: number;
    name: string;
}}

export default function {page_name}() {{
    const [items, setItems] = useState<{struct_name}Item[]>([]);

    useEffect(() => {{
        void apiRequest<{{ data: {struct_name}Item[] }}>('/api/{table_name}')
            .then((res) => setItems(res.data))
            .catch(() => toast.error('Gagal memuat data {table_name}.'));
    }}, []);

    const columns = useMemo<DataTableColumnDef<{struct_name}Item>[]>(
        () => [
            {{ accessorKey: 'id', header: 'ID' }},
            {{ accessorKey: 'name', header: 'Nama' }},
        ],
        [],
    );

    return (
        <div className="mx-auto max-w-4xl px-6 py-10">
            <h1 className="mb-4 text-2xl font-semibold">{struct_name}</h1>
            <DataTable data={{items}} columns={{columns}} searchPlaceholder="Cari {table_name}..." />
        </div>
    );
}}
"#
        );
        fs::write(&page_path, page_src)?;
        summary.push_str(&format!("\nCreated React page at {}", page_path.display()));
    }

    summary.push_str(&format!(
        "\n\nNext steps:\n  1. Register `/api/{table_name}` routes in `src/routes/web.rs`\n  2. Run `taoh migrate` and `taoh types:generate`"
    ));

    Ok(summary)
}

pub fn make_model(
    name: &str,
    with_migration: bool,
    with_factory: bool,
    with_policy: bool,
    with_seeder: bool,
) -> io::Result<String> {
    let base = Path::new(".");
    make_model_in(base, name, with_migration, with_factory, with_policy, with_seeder)
}

pub fn make_model_in(
    root: &Path,
    name: &str,
    with_migration: bool,
    with_factory: bool,
    with_policy: bool,
    with_seeder: bool,
) -> io::Result<String> {
    validate_identifier(name)?;

    let struct_name = to_pascal_case(name);
    let module_name = to_snake_case(name);
    let table_name = pluralize(&module_name);

    let models_dir = root.join("src/models");
    fs::create_dir_all(&models_dir)?;

    let model_path = models_dir.join(format!("{module_name}.rs"));
    if model_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("model `{}` already exists", model_path.display()),
        ));
    }

    let mut content = String::new();
    if with_policy {
        content.push_str("use taoh::auth::policy;\n");
    }
    if with_factory {
        content.push_str("use taoh::model::{Faker, IntoCreate, create, factory, model};\n");
    } else {
        content.push_str("use taoh::model::model;\n");
    }
    content.push_str("use taoh::time::Timestamp;\n");
    if with_policy {
        content.push_str("\nuse crate::models::User;\n");
    }
    content.push_str(&format!(
        r#"
#[model]
pub struct {struct_name} {{
    pub id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}}
"#
    ));

    if with_factory {
        content.push_str(&format!(
            r#"
#[factory({struct_name})]
pub struct {struct_name}Factory;

impl {struct_name}Factory {{
    fn definition(fake: &mut Faker) -> impl IntoCreate<{struct_name}> {{
        create!({struct_name} {{
            name: fake.sentence(2..4),
        }})
    }}
}}
"#
        ));
    }

    if with_policy {
        content.push_str(&format!(
            r#"
#[policy]
pub struct {struct_name}Policy;

impl {struct_name}Policy {{
    pub fn view_any(_user: &User) -> bool {{
        true
    }}

    pub fn view(_user: &User, _record: &{struct_name}) -> bool {{
        true
    }}

    pub fn create(_user: &User) -> bool {{
        true
    }}

    pub fn update(_user: &User, _record: &{struct_name}) -> bool {{
        true
    }}

    pub fn delete(_user: &User, _record: &{struct_name}) -> bool {{
        true
    }}
}}
"#
        ));
    }

    fs::write(&model_path, content)?;
    append_mod_export(
        &models_dir.join("mod.rs"),
        &format!("pub mod {module_name};\npub use {module_name}::{struct_name};\n"),
        &format!("mod {module_name};"),
    )?;

    let mut summary = format!("Created model `{struct_name}` at {}", model_path.display());

    if with_migration {
        let migration_summary = make_migration_in(root, &format!("create_{table_name}_table"), Some(&table_name))?;
        summary.push('\n');
        summary.push_str(&migration_summary);
    }

    if with_seeder {
        let seeder_summary = make_seeder_in(root, &format!("{struct_name}Seeder"))?;
        summary.push('\n');
        summary.push_str(&seeder_summary);
    }

    Ok(summary)
}

pub fn make_seeder(name: &str) -> io::Result<String> {
    make_seeder_in(Path::new("."), name)
}

pub fn make_seeder_in(root: &Path, name: &str) -> io::Result<String> {
    validate_identifier(name)?;

    let raw_snake = to_snake_case(name);
    let fn_name = if raw_snake.ends_with("_seeder") {
        raw_snake
    } else {
        format!("{raw_snake}_seeder")
    };
    let dir = root.join("database/seeders");
    fs::create_dir_all(&dir)?;

    let file_path = dir.join(format!("{fn_name}.rs"));
    if file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("seeder `{}` already exists", file_path.display()),
        ));
    }

    let source = format!(
        r#"use taoh::db::seeder;

/// Seed test data for `{fn_name}`.
#[seeder(without_events)]
pub async fn {fn_name}() -> taoh::Result<()> {{
    tracing::info!("Running {fn_name}");
    Ok(())
}}
"#
    );

    fs::write(&file_path, source)?;
    append_mod_export(
        &dir.join("mod.rs"),
        &format!("pub mod {fn_name};\n"),
        &format!("mod {fn_name};"),
    )?;

    Ok(format!(
        "Created seeder `{fn_name}` at {}\n  Run it directly with `taoh db:seed {fn_name}`, or call `{fn_name}::{fn_name}().await?;` from `database/seeders/mod.rs`.",
        file_path.display()
    ))
}

pub fn make_migration(name: &str) -> io::Result<String> {
    make_migration_in(Path::new("."), name, None)
}

pub fn make_migration_in(root: &Path, name: &str, explicit_table: Option<&str>) -> io::Result<String> {
    validate_identifier(name)?;

    let slug = to_snake_case(name);
    let table_name = explicit_table
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| infer_table_name(&slug));

    let dir = root.join("database/migrations");
    fs::create_dir_all(&dir)?;

    let stamp = migration_timestamp();
    let file_name = format!("{stamp}_{slug}.rs");
    let file_path = dir.join(&file_name);

    let source = format!(
        r#"use taoh::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> taoh::Result<()> {{
    tx.schema()
        .create("{table_name}", |table| {{
            table.id();
            table.string("name");
            table.timestamps();
        }})
        .await
}}
"#
    );

    fs::write(&file_path, source)?;

    Ok(format!(
        "Created migration `{file_name}` at {}\n  Run `taoh migrate` to apply it.",
        file_path.display()
    ))
}

pub fn make_handler(name: &str) -> io::Result<String> {
    make_handler_in(Path::new("."), name)
}

pub fn make_handler_in(root: &Path, name: &str) -> io::Result<String> {
    validate_identifier(name)?;

    let module_name = to_snake_case(name);
    let resource_label = to_pascal_case(name);
    let dir = root.join("src/http/handlers");
    fs::create_dir_all(&dir)?;

    let file_path = dir.join(format!("{module_name}.rs"));
    if file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("handler `{}` already exists", file_path.display()),
        ));
    }

    let source = format!(
        r#"use serde_json::json;
use taoh::prelude::*;
use taoh::routing::Params;

pub async fn index() -> Json<serde_json::Value> {{
    Json(json!({{ "data": [] }}))
}}

pub async fn show(Params(id): Params<u64>) -> Json<serde_json::Value> {{
    Json(json!({{ "id": id, "resource": "{resource_label}" }}))
}}

pub async fn store() -> Response {{
    (StatusCode::CREATED, Json(json!({{ "created": true }}))).into_response()
}}

pub async fn update(Params(id): Params<u64>) -> Json<serde_json::Value> {{
    Json(json!({{ "id": id, "updated": true }}))
}}

pub async fn destroy(Params(id): Params<u64>) -> Json<serde_json::Value> {{
    Json(json!({{ "id": id, "deleted": true }}))
}}
"#
    );

    fs::write(&file_path, source)?;
    append_mod_export(
        &dir.join("mod.rs"),
        &format!("pub mod {module_name};\n"),
        &format!("mod {module_name};"),
    )?;

    Ok(format!(
        "Created CRUD handler `{module_name}` at {}\n  Register routes in `src/routes/web.rs` or `src/routes/api.rs`:\n    route.get(\"/{module_name}\", {module_name}::index);",
        file_path.display()
    ))
}

pub fn make_middleware(name: &str) -> io::Result<String> {
    make_middleware_in(Path::new("."), name)
}

pub fn make_middleware_in(root: &Path, name: &str) -> io::Result<String> {
    validate_identifier(name)?;

    let fn_name = to_snake_case(name);
    let dir = root.join("src/http/middleware");
    fs::create_dir_all(&dir)?;

    let file_path = dir.join(format!("{fn_name}.rs"));
    if file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("middleware `{}` already exists", file_path.display()),
        ));
    }

    let source = r#"use taoh::http::{Next, middleware};
use taoh::prelude::*;

#[middleware]
pub async fn handle(request: Request, next: Next) -> Response {
    next.run(request).await
}
"#;

    fs::write(&file_path, source)?;
    append_mod_export(
        &dir.join("mod.rs"),
        &format!("pub mod {fn_name};\n"),
        &format!("mod {fn_name};"),
    )?;

    Ok(format!(
        "Created middleware `{fn_name}` at {}\n  Attach it in `src/app.rs` via `web.append({fn_name}::handle)` or on a route via `.middleware({fn_name}::handle)`.",
        file_path.display()
    ))
}

pub fn make_job(name: &str) -> io::Result<String> {
    make_job_in(Path::new("."), name)
}

pub fn make_job_in(root: &Path, name: &str) -> io::Result<String> {
    validate_identifier(name)?;

    let struct_name = to_pascal_case(name);
    let module_name = to_snake_case(name);
    let dir = root.join("src/jobs");
    fs::create_dir_all(&dir)?;

    let file_path = dir.join(format!("{module_name}.rs"));
    if file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("job `{}` already exists", file_path.display()),
        ));
    }

    let source = format!(
        r#"use taoh::queue::{{Queueable, job}};

#[derive(Debug, Clone, Queueable)]
pub struct {struct_name} {{
    pub payload: String,
}}

#[job]
impl {struct_name} {{
    pub async fn handle(self) -> taoh::Result<()> {{
        tracing::info!(payload = %self.payload, "handling {struct_name}");
        Ok(())
    }}
}}
"#
    );

    fs::write(&file_path, source)?;
    append_mod_export(
        &dir.join("mod.rs"),
        &format!("pub mod {module_name};\npub use {module_name}::{struct_name};\n"),
        &format!("mod {module_name};"),
    )?;

    Ok(format!(
        "Created queued job `{struct_name}` at {}\n  Ensure `pub mod jobs;` is declared in `src/lib.rs`, then dispatch with `taoh::queue::dispatch({struct_name} {{ payload: ... }}).await?;`.",
        file_path.display()
    ))
}

pub fn make_command(name: &str) -> io::Result<String> {
    make_command_in(Path::new("."), name)
}

pub fn make_command_in(root: &Path, name: &str) -> io::Result<String> {
    validate_identifier(name)?;

    let struct_name = to_pascal_case(name);
    let module_name = to_snake_case(name);
    let command_slug = module_name.replace('_', "-");
    let dir = root.join("src/console");
    fs::create_dir_all(&dir)?;

    let file_path = dir.join(format!("{module_name}.rs"));
    if file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("command `{}` already exists", file_path.display()),
        ));
    }

    let source = format!(
        r#"use taoh::console::{{Console, command}};

/// Run the `{command_slug}` application command.
#[derive(Debug)]
#[command(name = "app:{command_slug}")]
pub struct {struct_name};

impl {struct_name} {{
    pub async fn handle(self, console: &Console) -> taoh::Result<()> {{
        console.info("Executed app:{command_slug}");
        Ok(())
    }}
}}
"#
    );

    fs::write(&file_path, source)?;
    append_mod_export(
        &dir.join("mod.rs"),
        &format!("pub mod {module_name};\n"),
        &format!("mod {module_name};"),
    )?;

    Ok(format!(
        "Created console command `app:{command_slug}` at {}\n  Run it with `taoh app:{command_slug}`.",
        file_path.display()
    ))
}

fn append_mod_export(mod_file: &Path, entry: &str, guard: &str) -> io::Result<()> {
    if mod_file.exists() {
        let mut existing = fs::read_to_string(mod_file)?;
        if !existing.contains(guard) {
            if !existing.ends_with('\n') && !existing.is_empty() {
                existing.push('\n');
            }
            existing.push_str(entry);
            fs::write(mod_file, existing)?;
        }
    } else {
        fs::write(mod_file, entry)?;
    }

    Ok(())
}

fn validate_identifier(name: &str) -> io::Result<()> {
    if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "name must contain only letters, digits, `-`, or `_`",
        ));
    }
    Ok(())
}

fn to_snake_case(input: &str) -> String {
    let mut out = String::new();
    for (idx, ch) in input.chars().enumerate() {
        if ch == '-' || ch == '_' {
            if !out.ends_with('_') && !out.is_empty() {
                out.push('_');
            }
        } else if ch.is_ascii_uppercase() {
            if idx > 0 && !out.ends_with('_') {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn to_pascal_case(input: &str) -> String {
    to_snake_case(input)
        .split('_')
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

fn pluralize(word: &str) -> String {
    if word.ends_with('s') || word.ends_with('x') || word.ends_with('z') {
        format!("{word}es")
    } else if let Some(stem) = word.strip_suffix('y') {
        format!("{stem}ies")
    } else {
        format!("{word}s")
    }
}

fn infer_table_name(slug: &str) -> String {
    if let Some(rest) = slug.strip_prefix("create_") {
        return rest.strip_suffix("_table").unwrap_or(rest).to_owned();
    }
    slug.to_owned()
}

fn migration_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Civil date/time from Unix timestamp (Howard Hinnant's algorithm)
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);

    format!("{year:04}_{month:02}_{day:02}_{hour:02}{minute:02}{second:02}")
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn temp_workspace(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("taoh-cli-gen-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn generates_model_migration_handler_middleware_job_and_command() {
        let dir = temp_workspace("all");

        let model_out = make_model_in(&dir, "CourseCategory", true, true, true, false).unwrap();
        assert!(model_out.contains("CourseCategory"));
        assert!(dir.join("src/models/course_category.rs").exists());
        let model_src = fs::read_to_string(dir.join("src/models/course_category.rs")).unwrap();
        assert!(model_src.contains("pub struct CourseCategory"));
        assert!(model_src.contains("#[factory(CourseCategory)]"));
        assert!(model_src.contains("#[policy]"));
        assert!(fs::read_to_string(dir.join("src/models/mod.rs")).unwrap().contains("pub mod course_category;"));

        let migrations: Vec<_> = fs::read_dir(dir.join("database/migrations"))
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert_eq!(migrations.len(), 1);
        let mig_src = fs::read_to_string(migrations[0].path()).unwrap();
        assert!(mig_src.contains("\"course_categories\""));

        make_handler_in(&dir, "courses").unwrap();
        assert!(dir.join("src/http/handlers/courses.rs").exists());

        make_middleware_in(&dir, "audit-request").unwrap();
        assert!(dir.join("src/http/middleware/audit_request.rs").exists());

        make_job_in(&dir, "send-welcome-email").unwrap();
        assert!(dir.join("src/jobs/send_welcome_email.rs").exists());

        make_command_in(&dir, "sync-reports").unwrap();
        assert!(dir.join("src/console/sync_reports.rs").exists());

        make_seeder_in(&dir, "UserSeeder").unwrap();
        assert!(dir.join("database/seeders/user_seeder.rs").exists());
        assert!(
            fs::read_to_string(dir.join("database/seeders/mod.rs"))
                .unwrap()
                .contains("pub mod user_seeder;")
        );

        make_crud_in(&dir, "Article").unwrap();
        assert!(dir.join("src/models/article.rs").exists());
        assert!(dir.join("database/seeders/article_seeder.rs").exists());
        assert!(dir.join("src/http/handlers/articles.rs").exists());
        assert!(dir.join("resources/js/store/slices/articleSlice.ts").exists());
        assert!(dir.join("resources/js/pages/ArticlePage.tsx").exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
