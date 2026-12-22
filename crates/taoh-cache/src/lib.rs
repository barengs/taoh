//! Part of Taoh Framework: the cache, atomic locks, and rate limiting.
//!
//! This crate is internal. The `laravel-rust` package re-exports all of it, and applications depend
//! on that package. Its library is named `laravel`, as every crate of the framework is, so type
//! names and compiler errors read `taoh::…`.

extern crate self as taoh;

pub mod cache;
pub mod rate_limit;

#[doc(hidden)]
pub use taoh_core::*;
#[cfg(feature = "redis")]
#[doc(hidden)]
pub use taoh_redis::redis;
