//! The parts of error handling that the core needs: panics as errors, and reporting.

pub mod panic;
pub mod report;

pub use taoh_macros::Status;

pub use self::report::__Status;

/// Bound parameter metadata exposed in development SQL error diagnostics.
///
/// Values remain redacted (`None`) unless explicitly bound with `bind_visible`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SqlBindingInfo {
    /// Rust type name of the bound parameter.
    pub type_name: String,
    /// Optional debug representation when bound visibly.
    pub value: Option<String>,
}

/// Structured SQL and database error details rendered by the debug page and dev JSON payload.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SqlErrorInfo {
    /// Database engine error message.
    pub reason: String,
    /// SQL query with placeholders (empty for non-query connection/pool errors).
    pub sql: String,
    /// Configured connection name (e.g. `postgres`, `mysql`, `sqlite`).
    pub connection: String,
    /// SQL dialect / driver name.
    pub driver: String,
    /// SQLSTATE or engine error code when reported.
    pub code: Option<String>,
    /// Violated constraint name when reported.
    pub constraint: Option<String>,
    /// Normalized error classification (e.g. `UniqueViolation`, `ForeignKeyViolation`).
    pub kind: Option<String>,
    /// Bound parameters in placeholder order.
    pub bindings: Vec<SqlBindingInfo>,
    /// Query duration in microseconds, when available.
    pub elapsed_us: Option<u64>,
    /// Actionable developer hint for fixing the SQL or database failure.
    pub hint: Option<String>,
}

/// Internal hook submitted by `taoh-database` via `inventory::submit!` so HTTP error rendering
/// can display structured SQL diagnostics without a direct crate cycle.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct SqlErrorExtractor(pub fn(&crate::error::Error) -> Option<SqlErrorInfo>);

impl std::fmt::Debug for SqlErrorExtractor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SqlErrorExtractor").finish_non_exhaustive()
    }
}

inventory::collect!(SqlErrorExtractor);

/// Extracts structured SQL/database error details when `error` originated from the database layer.
#[doc(hidden)]
#[must_use]
pub fn extract_sql_error(error: &crate::error::Error) -> Option<SqlErrorInfo> {
    inventory::iter::<SqlErrorExtractor>().find_map(|extractor| (extractor.0)(error))
}

/// Return the client-facing message for `error`, using the same rules as Laravel's default JSON
/// error responses.
///
/// For a client error (`4xx`), this strips developer [context](crate::Error::context) and returns
/// the message of the error that chose the status, or the `abort` message. For a server failure
/// (`5xx`), this returns `"Server Error"` outside debug mode unless
/// [`abort_with`](crate::abort_with) raised the error, and returns the full error message when
/// `APP_DEBUG` is on.
///
/// ```
/// # use taoh::Application;
/// # use taoh::config::Env;
/// # use taoh::errors;
/// # async fn example() {
/// let app = Application::configure()
///     .replace_env(Env::from_iter([("APP_DEBUG", "false")]))
///     .create();
///
/// app.scope(async || {
///     let not_found = taoh::abort(404).context("loading invoice 42");
///     assert_eq!(errors::public_message(&not_found), "Not Found");
///
///     let failure = taoh::Error::from(std::io::Error::other("the disk is full"));
///     assert_eq!(errors::public_message(&failure), "Server Error");
/// }).await;
/// # }
/// ```
///
/// # Panics
///
/// Panics outside an application context.
#[track_caller]
#[must_use]
pub fn public_message(error: &crate::error::Error) -> String {
    use crate::context::Internals as _;

    let context = crate::context::Context::expect("taoh::errors::public_message()");
    context.reporter().public_message(error, context.config().app.debug)
}
