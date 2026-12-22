//! The HTTP client of Taoh Framework, for sending requests to other services and faking them in
//! tests.
//!
//! This crate is internal. The `laravel-rust` package re-exports all of it, and applications depend
//! on that package. Its library is named `laravel`, as every crate of the framework is, so type
//! names and compiler errors read `taoh::…`.

extern crate self as taoh;

pub mod http;

#[doc(hidden)]
pub use taoh_core::*;
