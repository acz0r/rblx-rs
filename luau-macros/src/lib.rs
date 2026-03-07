use proc_macro::TokenStream;
use crate::luau_quote::{comptime_parse_impl, fragment_impl, parse_file_impl};

mod luau_lex;
mod luau_quote;

/// Parse a complete, statically-known Luau block at **compile time**.
///
/// No interpolation (`${}`) is allowed — use [`fragment!`] for that.
/// Any syntax error is a Rust compile error. Returns a [`luau::LuauBlock`].
#[proc_macro]
pub fn comptime_parse(input: TokenStream) -> TokenStream {
    match comptime_parse_impl(input.into()) {
        Ok(output) => output.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Load and fully validate a `.luau` file at **compile time**.
///
/// Accepts a path string literal relative to `CARGO_MANIFEST_DIR`.
/// File changes trigger recompilation. Returns a [`luau::LuauBlock`].
#[proc_macro]
pub fn parse_file(input: TokenStream) -> TokenStream {
    match parse_file_impl(input.into()) {
        Ok(output) => output.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// Build a Luau source fragment with **compile-time structural validation**
/// and optional **runtime `${}` interpolation**.
///
/// Placeholder identifiers stand in for `${}` slots during validation.
/// Each slot value must implement [`luau::IntoLuauSource`].
/// Returns a [`luau::LuauFragment`].
#[proc_macro]
pub fn fragment(input: TokenStream) -> TokenStream {
    match fragment_impl(input.into()) {
        Ok(output) => output.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
