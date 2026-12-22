//! The database layer of Taoh Framework: connections, the query builder, models, and pagination.
//!
//! This crate is internal. The `laravel-rust` package re-exports all of it, and applications depend
//! on that package. Its library is named `laravel`, as every crate of the framework is, so type
//! names and compiler errors read `taoh::…`.

extern crate self as taoh;

pub mod crypt;
#[cfg(feature = "database")]
pub mod db;
#[cfg(feature = "database")]
pub mod model;
pub mod pagination;

#[doc(hidden)]
pub use taoh_core::*;
