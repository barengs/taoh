use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn make_auth(jwt: bool, force: bool) -> io::Result<String> {
    make_auth_in(Path::new("."), jwt, force)
}

pub fn make_auth_in(root: &Path, _jwt: bool, force: bool) -> io::Result<String> {
    let services_dir = root.join("src/services");
    let middleware_dir = root.join("src/http/middleware");
    let handlers_dir = root.join("src/http/handlers");
    let js_services_dir = root.join("resources/js/services");

    fs::create_dir_all(&services_dir)?;
    fs::create_dir_all(&middleware_dir)?;
    fs::create_dir_all(&handlers_dir)?;
    fs::create_dir_all(&js_services_dir)?;

    let jwt_service_path = services_dir.join("jwt.rs");
    let jwt_middleware_path = middleware_dir.join("jwt_auth.rs");
    let jwt_handler_path = handlers_dir.join("jwt_auth.rs");
    let jwt_client_path = js_services_dir.join("jwtAuth.ts");

    if !force {
        for path in [&jwt_service_path, &jwt_middleware_path, &jwt_handler_path, &jwt_client_path] {
            if path.exists() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    format!("`{}` already exists (re-run with `--force` to overwrite)", path.display()),
                ));
            }
        }
    }

    let jwt_service_src = r#"use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use taoh::crypt::jwt::{JwtClaims, JwtError, decode_hs256, encode_hs256};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JwtTokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
}

#[derive(Debug, Clone)]
pub struct JwtConfig {
    pub secret: Vec<u8>,
    pub access_ttl_secs: u64,
    pub refresh_ttl_secs: u64,
}

impl JwtConfig {
    /// Loads JWT configuration from `JWT_SECRET` (fallback `APP_KEY`),
    /// `JWT_TTL_MINUTES` (default 60), and `JWT_REFRESH_TTL_DAYS` (default 7).
    #[must_use]
    pub fn from_env() -> Self {
        let secret = std::env::var("JWT_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| std::env::var("APP_KEY").ok().filter(|s| !s.trim().is_empty()))
            .unwrap_or_else(|| "taoh-dev-jwt-secret-change-me".to_owned());

        let access_mins = std::env::var("JWT_TTL_MINUTES")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(60);
        let refresh_days = std::env::var("JWT_REFRESH_TTL_DAYS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(7);

        Self {
            secret: secret.into_bytes(),
            access_ttl_secs: access_mins * 60,
            refresh_ttl_secs: refresh_days * 24 * 60 * 60,
        }
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Issues a signed HS256 access + refresh JWT pair for `user_id`.
pub fn issue_token_pair(user_id: u64, roles: Vec<String>) -> Result<JwtTokenPair, JwtError> {
    let cfg = JwtConfig::from_env();
    let now = unix_now();

    let access_claims = JwtClaims {
        sub: user_id.to_string(),
        iat: now,
        exp: now + cfg.access_ttl_secs,
        token_type: "access".to_owned(),
        jti: taoh::str::random(24),
        roles: roles.clone(),
    };
    let refresh_claims = JwtClaims {
        sub: user_id.to_string(),
        iat: now,
        exp: now + cfg.refresh_ttl_secs,
        token_type: "refresh".to_owned(),
        jti: taoh::str::random(24),
        roles,
    };

    Ok(JwtTokenPair {
        access_token: encode_hs256(&access_claims, &cfg.secret)?,
        refresh_token: encode_hs256(&refresh_claims, &cfg.secret)?,
        token_type: "Bearer",
        expires_in: cfg.access_ttl_secs,
    })
}

/// Verifies an HS256 access token and ensures `token_type == "access"`.
pub fn verify_access(token: &str) -> Result<JwtClaims, JwtError> {
    let cfg = JwtConfig::from_env();
    let claims = decode_hs256(token, &cfg.secret, unix_now())?;
    if claims.token_type != "access" {
        return Err(JwtError::InvalidTokenType);
    }
    Ok(claims)
}

/// Verifies an HS256 refresh token and ensures `token_type == "refresh"`.
pub fn verify_refresh(token: &str) -> Result<JwtClaims, JwtError> {
    let cfg = JwtConfig::from_env();
    let claims = decode_hs256(token, &cfg.secret, unix_now())?;
    if claims.token_type != "refresh" {
        return Err(JwtError::InvalidTokenType);
    }
    Ok(claims)
}
"#;

    let jwt_middleware_src = r#"use serde_json::json;
use taoh::http::{Next, StatusCode, middleware};
use taoh::prelude::*;

use crate::services::jwt;

/// Protects stateless API routes with `Authorization: Bearer <jwt>`.
#[middleware]
pub async fn jwt_auth(mut request: Request, next: Next) -> Response {
    let bearer = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim);

    let Some(token) = bearer else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Missing Authorization Bearer token." })),
        )
            .into_response();
    };

    match jwt::verify_access(token) {
        Ok(claims) => {
            request.extensions_mut().insert(claims);
            next.run(request).await
        }
        Err(error) => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": error.to_string() })),
        )
            .into_response(),
    }
}
"#;

    let jwt_handler_src = r#"use serde::Serialize;
use serde_json::json;
use taoh::crypt::jwt::JwtClaims;
use taoh::hash::Password;
use taoh::http::StatusCode;
use taoh::model::create;
use taoh::prelude::*;
use taoh::rbac::HasRoles;

use crate::models::User;
use crate::services::jwt::{self, JwtTokenPair};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JwtUserSummary {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub roles: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JwtAuthResponse {
    pub user: JwtUserSummary,
    #[serde(flatten)]
    pub tokens: JwtTokenPair,
}

#[taoh::input]
#[validate(anyone)]
pub struct JwtRegisterInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

#[taoh::input]
#[validate(anyone)]
pub struct JwtLoginInput {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

#[taoh::input]
#[validate(anyone)]
pub struct JwtRefreshInput {
    #[validate(required)]
    pub refresh_token: String,
}

pub async fn register(Valid(input): Valid<JwtRegisterInput>) -> taoh::Result<Response> {
    let user = create!(User {
        name: input.name,
        email: input.email.trim().to_ascii_lowercase(),
        password: input.password,
    })
    .await?;

    let roles = user.role_names().await?;
    let tokens = jwt::issue_token_pair(user.id, roles.clone())
        .map_err(|e| taoh::error::fail(e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(JwtAuthResponse {
            user: JwtUserSummary {
                id: user.id,
                name: user.name,
                email: user.email,
                roles,
            },
            tokens,
        }),
    )
        .into_response())
}

pub async fn login(Valid(input): Valid<JwtLoginInput>) -> taoh::Result<Response> {
    let email = input.email.trim().to_ascii_lowercase();
    let Some(user) = User::query().filter(User::email.eq(email.as_str())).first().await? else {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Email atau password tidak valid." })),
        )
            .into_response());
    };

    if !taoh::hash::check(&input.password, &user.password).await? {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Email atau password tidak valid." })),
        )
            .into_response());
    }

    let roles = user.role_names().await?;
    let tokens = jwt::issue_token_pair(user.id, roles.clone())
        .map_err(|e| taoh::error::fail(e.to_string()))?;

    Ok(Json(JwtAuthResponse {
        user: JwtUserSummary {
            id: user.id,
            name: user.name,
            email: user.email,
            roles,
        },
        tokens,
    })
    .into_response())
}

pub async fn refresh(Valid(input): Valid<JwtRefreshInput>) -> taoh::Result<Response> {
    let claims = match jwt::verify_refresh(&input.refresh_token) {
        Ok(claims) => claims,
        Err(error) => {
            return Ok((
                StatusCode::UNAUTHORIZED,
                Json(json!({ "message": error.to_string() })),
            )
                .into_response());
        }
    };

    let user_id: u64 = claims.sub.parse().or_abort(401)?;
    let Some(user) = User::find(user_id).await? else {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Pengguna tidak ditemukan." })),
        )
            .into_response());
    };

    let roles = user.role_names().await?;
    let tokens = jwt::issue_token_pair(user.id, roles.clone())
        .map_err(|e| taoh::error::fail(e.to_string()))?;

    Ok(Json(JwtAuthResponse {
        user: JwtUserSummary {
            id: user.id,
            name: user.name,
            email: user.email,
            roles,
        },
        tokens,
    })
    .into_response())
}

pub async fn me(request: Request) -> taoh::Result<Response> {
    let Some(claims) = request.extensions().get::<JwtClaims>().cloned() else {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Unauthenticated." })),
        )
            .into_response());
    };

    let user_id: u64 = claims.sub.parse().or_abort(401)?;
    let Some(user) = User::find(user_id).await? else {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Pengguna tidak ditemukan." })),
        )
            .into_response());
    };
    let roles = user.role_names().await?;

    Ok(Json(json!({
        "user": JwtUserSummary {
            id: user.id,
            name: user.name,
            email: user.email,
            roles,
        },
        "claims": claims,
    }))
    .into_response())
}

pub async fn logout() -> Response {
    Json(json!({ "message": "Logged out. Discard the client JWT tokens." })).into_response()
}
"#;

    let jwt_client_src = r#"export interface JwtUserSummary {
    id: number;
    name: string;
    email: string;
    roles: string[];
}

export interface JwtAuthResponse {
    user: JwtUserSummary;
    accessToken: string;
    refreshToken: string;
    tokenType: 'Bearer';
    expiresIn: number;
}

const ACCESS_KEY = 'taoh_jwt_access';
const REFRESH_KEY = 'taoh_jwt_refresh';

export function getAccessToken(): string | null {
    return typeof localStorage !== 'undefined' ? localStorage.getItem(ACCESS_KEY) : null;
}

export function getRefreshToken(): string | null {
    return typeof localStorage !== 'undefined' ? localStorage.getItem(REFRESH_KEY) : null;
}

export function saveJwtTokens(accessToken: string, refreshToken: string): void {
    if (typeof localStorage === 'undefined') {
        return;
    }
    localStorage.setItem(ACCESS_KEY, accessToken);
    localStorage.setItem(REFRESH_KEY, refreshToken);
}

export function clearJwtTokens(): void {
    if (typeof localStorage === 'undefined') {
        return;
    }
    localStorage.removeItem(ACCESS_KEY);
    localStorage.removeItem(REFRESH_KEY);
}

export async function jwtLogin(email: string, password: string): Promise<JwtAuthResponse> {
    const res = await fetch('/api/jwt/login', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
        body: JSON.stringify({ email, password }),
    });
    if (!res.ok) {
        throw new Error('Login JWT gagal.');
    }
    const payload = (await res.json()) as JwtAuthResponse;
    saveJwtTokens(payload.accessToken, payload.refreshToken);
    return payload;
}

export async function jwtRegister(
    name: string,
    email: string,
    password: string,
    passwordConfirmation: string,
): Promise<JwtAuthResponse> {
    const res = await fetch('/api/jwt/register', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
        body: JSON.stringify({
            name,
            email,
            password,
            password_confirmation: passwordConfirmation,
        }),
    });
    if (!res.ok) {
        throw new Error('Registrasi JWT gagal.');
    }
    const payload = (await res.json()) as JwtAuthResponse;
    saveJwtTokens(payload.accessToken, payload.refreshToken);
    return payload;
}

export async function jwtRefresh(): Promise<JwtAuthResponse | null> {
    const refreshToken = getRefreshToken();
    if (!refreshToken) {
        return null;
    }
    const res = await fetch('/api/jwt/refresh', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
        body: JSON.stringify({ refresh_token: refreshToken }),
    });
    if (!res.ok) {
        clearJwtTokens();
        return null;
    }
    const payload = (await res.json()) as JwtAuthResponse;
    saveJwtTokens(payload.accessToken, payload.refreshToken);
    return payload;
}

export async function jwtFetch<T>(path: string, init: RequestInit = {}): Promise<T> {
    const makeRequest = (token: string | null) => {
        const headers = new Headers(init.headers);
        headers.set('Accept', 'application/json');
        if (token) {
            headers.set('Authorization', `Bearer ${token}`);
        }
        return fetch(path, { ...init, headers });
    };

    let response = await makeRequest(getAccessToken());
    if (response.status === 401) {
        const refreshed = await jwtRefresh();
        if (refreshed) {
            response = await makeRequest(refreshed.accessToken);
        }
    }

    if (!response.ok) {
        throw new Error(`JWT request failed (${response.status})`);
    }
    return (await response.json()) as T;
}

export async function jwtLogout(): Promise<void> {
    clearJwtTokens();
    await fetch('/api/jwt/logout', { method: 'POST', headers: { Accept: 'application/json' } });
}
"#;

    fs::write(&jwt_service_path, jwt_service_src)?;
    append_mod_export(&services_dir.join("mod.rs"), "pub mod jwt;\n", "mod jwt;")?;

    fs::write(&jwt_middleware_path, jwt_middleware_src)?;
    append_mod_export(
        &middleware_dir.join("mod.rs"),
        "pub mod jwt_auth;\npub use jwt_auth::jwt_auth;\n",
        "mod jwt_auth;",
    )?;

    fs::write(&jwt_handler_path, jwt_handler_src)?;
    append_mod_export(&handlers_dir.join("mod.rs"), "pub mod jwt_auth;\n", "mod jwt_auth;")?;

    fs::write(&jwt_client_path, jwt_client_src)?;

    Ok(format!(
        "Scaffolded JWT Authentication (HS256):\n  - {}\n  - {}\n  - {}\n  - {}\n\nNext steps:\n  1. Ensure `pub mod services;` is declared in `src/lib.rs`\n  2. Set `JWT_SECRET=<strong-random-secret>` in `.env`\n  3. Register routes in `src/routes/api.rs`:\n       route.prefix(\"/jwt\").group(|route| {{\n           route.post(\"/register\", jwt_auth::register);\n           route.post(\"/login\", jwt_auth::login);\n           route.post(\"/refresh\", jwt_auth::refresh);\n           route.post(\"/logout\", jwt_auth::logout);\n           route.get(\"/me\", jwt_auth::me).middleware(crate::http::middleware::jwt_auth);\n       }});",
        jwt_service_path.display(),
        jwt_middleware_path.display(),
        jwt_handler_path.display(),
        jwt_client_path.display(),
    ))
}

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

pub fn make_export(name: &str, model: Option<&str>) -> io::Result<String> {
    make_export_in(Path::new("."), name, model)
}

pub fn make_export_in(root: &Path, name: &str, model: Option<&str>) -> io::Result<String> {
    validate_identifier(name)?;
    if let Some(m) = model {
        validate_identifier(m)?;
    }

    let struct_name = {
        let pascal = to_pascal_case(name);
        if pascal.ends_with("Export") {
            pascal
        } else {
            format!("{pascal}Export")
        }
    };
    let module_name = to_snake_case(&struct_name);
    let model_name = model
        .map(to_pascal_case)
        .unwrap_or_else(|| infer_model_from_service(&struct_name, "Export"));
    let model_module = to_snake_case(&model_name);

    let dir = root.join("src/exports");
    fs::create_dir_all(&dir)?;
    let file_path = dir.join(format!("{module_name}.rs"));
    if file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("export service `{}` already exists", file_path.display()),
        ));
    }

    let fields = inspect_model_public_fields(root, &model_module);
    let export_fields: Vec<(String, String)> = if fields.is_empty() {
        vec![
            ("id".to_owned(), "u64".to_owned()),
            ("name".to_owned(), "String".to_owned()),
        ]
    } else {
        fields
    };

    let headers_lit = export_fields
        .iter()
        .map(|(f, _)| format!("\"{f}\""))
        .collect::<Vec<_>>()
        .join(", ");

    let row_exprs = export_fields
        .iter()
        .map(|(f, ty)| {
            if ty.starts_with("Option<") {
                format!(
                    "            record.{f}.as_ref().map(ToString::to_string).unwrap_or_default(),"
                )
            } else {
                format!("            record.{f}.to_string(),")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    let source = format!(
        r#"use taoh::http::{{StatusCode, header}};
use taoh::prelude::*;

use crate::models::{model_name};

/// Model-connected CSV export service for [`{model_name}`].
#[derive(Debug, Default, Clone, Copy)]
pub struct {struct_name};

impl {struct_name} {{
    /// Column headers written as the first CSV row.
    #[must_use]
    pub fn headers(&self) -> Vec<&'static str> {{
        vec![{headers_lit}]
    }}

    /// Maps a single [`{model_name}`] record into CSV cell values.
    #[must_use]
    pub fn map_row(&self, record: &{model_name}) -> Vec<String> {{
        vec![
{row_exprs}
        ]
    }}

    /// Queries all [`{model_name}`] records and serializes them into RFC 4180 CSV
    /// with a UTF-8 BOM for clean Microsoft Excel compatibility.
    pub async fn to_csv(&self) -> taoh::Result<String> {{
        let records = {model_name}::query()
            .order_by({model_name}::id)
            .get()
            .await?;

        let mut csv = String::from("\u{{FEFF}}");
        csv.push_str(&encode_csv_row(
            &self.headers().into_iter().map(str::to_owned).collect::<Vec<_>>(),
        ));

        for record in &records {{
            csv.push_str(&encode_csv_row(&self.map_row(record)));
        }}

        Ok(csv)
    }}

    /// Builds a downloadable HTTP `text/csv` attachment response.
    pub async fn to_response(&self, filename: &str) -> taoh::Result<Response> {{
        let csv = self.to_csv().await?;
        let safe_name: String = filename
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
            .collect();
        let download_name = if safe_name.is_empty() {{
            "{module_name}.csv".to_owned()
        }} else {{
            safe_name
        }};

        let mut response = (StatusCode::OK, csv).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            "text/csv; charset=utf-8".parse().expect("valid content-type"),
        );
        if let Ok(disposition) = format!("attachment; filename=\"{{download_name}}\"").parse() {{
            response.headers_mut().insert(header::CONTENT_DISPOSITION, disposition);
        }}

        Ok(response)
    }}
}}

fn encode_csv_row(cells: &[String]) -> String {{
    let mut line = String::new();
    for (idx, cell) in cells.iter().enumerate() {{
        if idx > 0 {{
            line.push(',');
        }}
        if cell.contains([',', '"', '\n', '\r']) {{
            line.push('"');
            line.push_str(&cell.replace('"', "\"\""));
            line.push('"');
        }} else {{
            line.push_str(cell);
        }}
    }}
    line.push_str("\r\n");
    line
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
        "Created export service `{struct_name}` (model: `{model_name}`) at {}\n  Ensure `pub mod exports;` is declared in `src/lib.rs`, then return `{struct_name}.to_response(\"{model_module}s.csv\").await` from a handler.",
        file_path.display()
    ))
}

pub fn make_import(name: &str, model: Option<&str>) -> io::Result<String> {
    make_import_in(Path::new("."), name, model)
}

pub fn make_import_in(root: &Path, name: &str, model: Option<&str>) -> io::Result<String> {
    validate_identifier(name)?;
    if let Some(m) = model {
        validate_identifier(m)?;
    }

    let struct_name = {
        let pascal = to_pascal_case(name);
        if pascal.ends_with("Import") {
            pascal
        } else {
            format!("{pascal}Import")
        }
    };
    let module_name = to_snake_case(&struct_name);
    let model_name = model
        .map(to_pascal_case)
        .unwrap_or_else(|| infer_model_from_service(&struct_name, "Import"));
    let model_module = to_snake_case(&model_name);
    let table_name = pluralize(&model_module);

    let dir = root.join("src/imports");
    fs::create_dir_all(&dir)?;
    let file_path = dir.join(format!("{module_name}.rs"));
    if file_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("import service `{}` already exists", file_path.display()),
        ));
    }

    let fields = inspect_model_public_fields(root, &model_module);
    let writable_fields: Vec<String> = fields
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| !matches!(name.as_str(), "id" | "created_at" | "updated_at" | "email_verified_at"))
        .collect();
    let required_fields: Vec<String> = if writable_fields.is_empty() {
        vec!["name".to_owned()]
    } else {
        writable_fields
    };

    let required_lit = required_fields
        .iter()
        .map(|f| format!("\"{f}\""))
        .collect::<Vec<_>>()
        .join(", ");

    let first_field = &required_fields[0];

    let source = format!(
        r#"use std::collections::HashMap;

use serde::Serialize;
use taoh::db::{{self, values}};

use crate::models::{model_name};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRowError {{
    pub row: usize,
    pub field: String,
    pub message: String,
}}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {{
    pub total_rows: usize,
    pub imported: usize,
    pub skipped: usize,
    pub errors: Vec<ImportRowError>,
}}

/// Model-connected CSV import service for [`{model_name}`] with row-level validation.
#[derive(Debug, Default, Clone, Copy)]
pub struct {struct_name};

impl {struct_name} {{
    /// Required CSV header names validated before importing rows.
    #[must_use]
    pub fn required_headers(&self) -> &'static [&'static str] {{
        &[{required_lit}]
    }}

    /// Imports UTF-8 CSV bytes (for example from an uploaded file).
    pub async fn import_bytes(&self, bytes: &[u8]) -> taoh::Result<ImportReport> {{
        let text = std::str::from_utf8(bytes)
            .map_err(|_| taoh::error::fail("CSV file must be valid UTF-8"))?;
        self.import_csv(text).await
    }}

    /// Validates and imports every data row from a CSV string into `{table_name}`,
    /// returning a structured [`ImportReport`] with exact row numbers for any failures.
    pub async fn import_csv(&self, csv: &str) -> taoh::Result<ImportReport> {{
        let clean = csv.strip_prefix('\u{{FEFF}}').unwrap_or(csv);
        let mut rows = parse_csv(clean);
        let Some(headers_raw) = rows.first().cloned() else {{
            return Ok(ImportReport {{
                total_rows: 0,
                imported: 0,
                skipped: 0,
                errors: vec![ImportRowError {{
                    row: 1,
                    field: "file".to_owned(),
                    message: "CSV file is empty.".to_owned(),
                }}],
            }});
        }};

        let headers: Vec<String> = headers_raw
            .into_iter()
            .map(|h| h.trim().to_ascii_lowercase())
            .collect();

        let mut errors = Vec::new();
        for required in self.required_headers() {{
            if !headers.iter().any(|h| h == required) {{
                errors.push(ImportRowError {{
                    row: 1,
                    field: (*required).to_owned(),
                    message: format!("Header wajib `{{required}}` tidak ditemukan."),
                }});
            }}
        }}
        if !errors.is_empty() {{
            return Ok(ImportReport {{
                total_rows: rows.len().saturating_sub(1),
                imported: 0,
                skipped: rows.len().saturating_sub(1),
                errors,
            }});
        }}

        let data_rows = rows.split_off(1);
        let total_rows = data_rows.len();
        let mut imported = 0usize;
        let mut skipped = 0usize;

        for (index, cells) in data_rows.into_iter().enumerate() {{
            let row_number = index + 2;
            if cells.iter().all(|c| c.trim().is_empty()) {{
                skipped += 1;
                continue;
            }}

            let mut map: HashMap<&str, String> = HashMap::new();
            for (col_idx, header) in headers.iter().enumerate() {{
                let value = cells.get(col_idx).map(|v| v.trim().to_owned()).unwrap_or_default();
                map.insert(header.as_str(), value);
            }}

            let mut row_valid = true;
            for required in self.required_headers() {{
                if map.get(*required).is_none_or(|v| v.is_empty()) {{
                    errors.push(ImportRowError {{
                        row: row_number,
                        field: (*required).to_owned(),
                        message: format!("Kolom `{{required}}` wajib diisi."),
                    }});
                    row_valid = false;
                }}
            }}

            if !row_valid {{
                skipped += 1;
                continue;
            }}

            match self.persist_row(&map).await {{
                Ok(()) => imported += 1,
                Err(err) => {{
                    skipped += 1;
                    errors.push(ImportRowError {{
                        row: row_number,
                        field: "{first_field}".to_owned(),
                        message: err.to_string(),
                    }});
                }}
            }}
        }}

        Ok(ImportReport {{
            total_rows,
            imported,
            skipped,
            errors,
        }})
    }}

    /// Persists a single validated CSV row into `{table_name}`.
    /// Customize this method to map additional columns of [`{model_name}`].
    async fn persist_row(&self, row: &HashMap<&str, String>) -> taoh::Result<()> {{
        let _ = std::marker::PhantomData::<{model_name}>;
        let now = taoh::now();
        let primary_val = row.get("{first_field}").map(String::as_str).unwrap_or_default();

        db::table("{table_name}")
            .insert(values! {{
                {first_field}: primary_val,
                created_at: &now,
                updated_at: &now,
            }})
            .await?;

        Ok(())
    }}
}}

fn parse_csv(input: &str) -> Vec<Vec<String>> {{
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;

    while let Some(ch) = chars.next() {{
        if in_quotes {{
            if ch == '"' {{
                if chars.peek() == Some(&'"') {{
                    let _ = chars.next();
                    cell.push('"');
                }} else {{
                    in_quotes = false;
                }}
            }} else {{
                cell.push(ch);
            }}
        }} else {{
            match ch {{
                '"' if cell.is_empty() => in_quotes = true,
                ',' => {{
                    row.push(std::mem::take(&mut cell));
                }}
                '\r' => {{
                    if chars.peek() == Some(&'\n') {{
                        let _ = chars.next();
                    }}
                    row.push(std::mem::take(&mut cell));
                    rows.push(std::mem::take(&mut row));
                }}
                '\n' => {{
                    row.push(std::mem::take(&mut cell));
                    rows.push(std::mem::take(&mut row));
                }}
                other => cell.push(other),
            }}
        }}
    }}

    if !cell.is_empty() || !row.is_empty() {{
        row.push(cell);
        rows.push(row);
    }}

    rows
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
        "Created import service `{struct_name}` (model: `{model_name}`) at {}\n  Ensure `pub mod imports;` is declared in `src/lib.rs`, then call `{struct_name}.import_bytes(&bytes).await` from an upload handler.",
        file_path.display()
    ))
}

fn infer_model_from_service(struct_name: &str, suffix: &str) -> String {
    let base = struct_name.strip_suffix(suffix).unwrap_or(struct_name);
    if let Some(stem) = base.strip_suffix("ies") {
        format!("{stem}y")
    } else if let Some(stem) = base.strip_suffix('s') {
        stem.to_owned()
    } else if base.is_empty() {
        "User".to_owned()
    } else {
        base.to_owned()
    }
}

fn inspect_model_public_fields(root: &Path, model_module: &str) -> Vec<(String, String)> {
    let path = root.join("src/models").join(format!("{model_module}.rs"));
    let Ok(source) = fs::read_to_string(path) else {
        return Vec::new();
    };

    let mut fields = Vec::new();
    let mut in_model_struct = false;
    let mut saw_model_attr = false;
    let mut skip_next = false;

    for raw_line in source.lines() {
        let line = raw_line.trim();
        if line.starts_with("#[model") {
            saw_model_attr = true;
            continue;
        }
        if saw_model_attr && line.starts_with("pub struct ") && line.ends_with('{') {
            in_model_struct = true;
            saw_model_attr = false;
            continue;
        }
        if !in_model_struct {
            continue;
        }
        if line == "}" {
            break;
        }
        if line.contains("serde(skip)") {
            skip_next = true;
            continue;
        }
        if let Some(rest) = line.strip_prefix("pub ")
            && let Some((field_name, field_type)) = rest.split_once(':')
        {
            let name = field_name.trim();
            let ty = field_type.trim().trim_end_matches(',').trim();
            if skip_next || matches!(name, "password" | "remember_token" | "token_hash") {
                skip_next = false;
                continue;
            }
            fields.push((name.to_owned(), ty.to_owned()));
        }
        skip_next = false;
    }

    fields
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

        make_auth_in(&dir, true, false).unwrap();
        assert!(dir.join("src/services/jwt.rs").exists());
        assert!(dir.join("src/http/middleware/jwt_auth.rs").exists());
        assert!(dir.join("src/http/handlers/jwt_auth.rs").exists());
        assert!(dir.join("resources/js/services/jwtAuth.ts").exists());

        make_crud_in(&dir, "Article").unwrap();
        assert!(dir.join("src/models/article.rs").exists());
        assert!(dir.join("database/seeders/article_seeder.rs").exists());
        assert!(dir.join("src/http/handlers/articles.rs").exists());
        assert!(dir.join("resources/js/store/slices/articleSlice.ts").exists());
        assert!(dir.join("resources/js/pages/ArticlePage.tsx").exists());

        make_export_in(&dir, "ArticlesExport", Some("Article")).unwrap();
        let export_src = fs::read_to_string(dir.join("src/exports/articles_export.rs")).unwrap();
        assert!(export_src.contains("pub struct ArticlesExport"));
        assert!(export_src.contains("use crate::models::Article;"));
        assert!(export_src.contains("\"name\""));

        make_import_in(&dir, "ArticlesImport", Some("Article")).unwrap();
        let import_src = fs::read_to_string(dir.join("src/imports/articles_import.rs")).unwrap();
        assert!(import_src.contains("pub struct ArticlesImport"));
        assert!(import_src.contains("use crate::models::Article;"));
        assert!(import_src.contains("ImportReport"));

        let _ = fs::remove_dir_all(&dir);
    }
}
