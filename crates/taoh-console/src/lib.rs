//! The console of Taoh Framework: commands, output, prompts, progress, and signals.
//!
//! This crate is internal. The `laravel-rust` package re-exports all of it, and applications depend
//! on that package. Its library is named `laravel`, as every crate of the framework is, so type
//! names and compiler errors read `taoh::…`.

extern crate self as taoh;

pub mod console;

#[doc(hidden)]
pub use taoh_cache::cache;
#[doc(hidden)]
pub use taoh_cache::rate_limit;
#[doc(hidden)]
pub use taoh_core::*;
