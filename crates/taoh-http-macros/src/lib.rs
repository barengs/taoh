//! Taoh Framework's procedural macros for requests, authentication, and routing.
//!
//! Use these macros through the `laravel` crate, which re-exports and documents them:
//!
//! - `#[taoh::auth::page]` and `taoh::auth::{Authenticatable, MustVerifyEmail, policy}`
//! - `#[taoh::input]` and `#[taoh::query]`
//! - `#[taoh::http::middleware]`
//! - `taoh::routing::{resource!, debug_handler}`

mod auth_page;
mod authenticatable;
mod debug_handler;
mod input;
mod middleware;
mod policy;
mod query;
mod resource;

use taoh_macro_support::{self as syntax, NoArguments, attribute, expand};
use proc_macro::TokenStream;

#[proc_macro_derive(Authenticatable, attributes(auth))]
pub fn authenticatable(input: TokenStream) -> TokenStream {
    expand(input, authenticatable::expand)
}

#[proc_macro_derive(MustVerifyEmail, attributes(auth))]
pub fn must_verify_email(input: TokenStream) -> TokenStream {
    expand(input, authenticatable::expand_must_verify_email)
}

#[proc_macro_attribute]
pub fn auth_page(args: TokenStream, input: TokenStream) -> TokenStream {
    attribute(
        args,
        input,
        "`#[taoh::auth::page]` goes on the async handler of the page",
        auth_page::expand,
    )
}

#[proc_macro_attribute]
pub fn input(args: TokenStream, input: TokenStream) -> TokenStream {
    attribute(
        args,
        input,
        "`#[taoh::input]` goes on a struct with named fields",
        input::expand,
    )
}

#[proc_macro_attribute]
pub fn query(args: TokenStream, input: TokenStream) -> TokenStream {
    attribute(
        args,
        input,
        "`#[taoh::query]` goes on a struct with named fields",
        query::expand,
    )
}

#[proc_macro]
pub fn resource(input: TokenStream) -> TokenStream {
    expand(input, resource::expand)
}

#[proc_macro_attribute]
pub fn debug_handler(args: TokenStream, input: TokenStream) -> TokenStream {
    attribute(
        args,
        input,
        "`#[debug_handler]` goes on a handler function",
        |NoArguments, function| debug_handler::expand(function),
    )
}

#[proc_macro_attribute]
pub fn middleware(args: TokenStream, input: TokenStream) -> TokenStream {
    attribute(
        args,
        input,
        "`#[middleware]` goes on an async function",
        |NoArguments, function| middleware::expand(function),
    )
}

#[proc_macro_attribute]
pub fn policy(args: TokenStream, input: TokenStream) -> TokenStream {
    attribute(
        args,
        input,
        "`#[policy]` goes on the impl of a policy struct, as in `#[policy] impl PostPolicy { .. }`",
        |NoArguments, implementation| policy::expand(implementation),
    )
}
