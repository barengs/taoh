//! Part of Taoh Framework: mail, notifications, SMS, and Slack.
//!
//! This crate is internal. The `laravel-rust` package re-exports all of it, and applications depend
//! on that package. Its library is named `laravel`, as every crate of the framework is, so type
//! names and compiler errors read `taoh::…`.

extern crate self as taoh;

pub mod mail;
pub mod notification;
pub mod slack;
pub mod sms;

#[doc(hidden)]
pub use taoh_core::*;
#[doc(hidden)]
pub use taoh_http::auth;
#[doc(hidden)]
pub use taoh_http::axum;
#[doc(hidden)]
pub use taoh_http::broadcast;
#[doc(hidden)]
pub use taoh_http::cookie;
#[doc(hidden)]
pub use taoh_http::errors;
#[doc(hidden)]
pub use taoh_http::head;
#[doc(hidden)]
pub use taoh_http::http;
#[doc(hidden)]
pub use taoh_http::routing;
#[doc(hidden)]
pub use taoh_http::session;
#[doc(hidden)]
pub use taoh_http::storage;
#[doc(hidden)]
pub use taoh_http::url;
#[doc(hidden)]
pub use taoh_http::validation;
#[doc(hidden)]
pub use taoh_http::view;
#[doc(hidden)]
pub use taoh_queue::queue;
