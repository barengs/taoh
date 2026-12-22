//! Part of Taoh Framework: full-text search over models, with the index kept in sync with
//! model writes.
//!
//! This crate is internal. The `laravel-rust` package re-exports all of it, and applications depend
//! on that package. Its library is named `laravel`, as every crate of the framework is, so type
//! names and compiler errors read `taoh::…`.

extern crate self as taoh;

pub mod search;

#[doc(hidden)]
pub use taoh_cache::cache;
#[doc(hidden)]
pub use taoh_cache::rate_limit;
#[doc(hidden)]
pub use taoh_client::http;
#[doc(hidden)]
pub use taoh_console::console;
#[doc(hidden)]
pub use taoh_core::*;
#[doc(hidden)]
pub use taoh_database::crypt;
#[doc(hidden)]
pub use taoh_database::db;
#[doc(hidden)]
pub use taoh_database::model;
#[doc(hidden)]
pub use taoh_database::pagination;
#[doc(hidden)]
pub use taoh_events::broadcast;
#[doc(hidden)]
pub use taoh_events::event;
#[doc(hidden)]
pub use taoh_queue::queue;
