pub use luau_quote_macros::{parse, quote};

#[doc(hidden)]
pub use full_moon;

// ── LuauBlock ────────────────────────────────────────────────────────────────

/// A syntactically validated Luau block produced by the [`parse!`] macro.
///
/// The only way to construct a `LuauBlock` from outside this crate is through
/// `parse!`. The `#[doc(hidden)]` `__from_source` constructor is exclusively
/// called by macro-generated code, which guarantees the source was validated
/// at compile time.
#[derive(Debug, Clone)]
pub struct LuauBlock(full_moon::ast::Block);

impl LuauBlock {
    /// Called exclusively by `parse!`-generated code.
    ///
    /// `src` must be valid Luau source. For the static (no-interpolation) case
    /// that invariant is guaranteed by compile-time validation. For the
    /// interpolated case it relies on [`IntoLuauSource`] implementations
    /// producing valid Luau for their type.
    #[doc(hidden)]
    pub fn __from_source(src: String) -> Self {
        Self(
            full_moon::parse(&src)
                .expect(
                    "luau_quote::parse!: source failed to parse at runtime. \
                     An IntoLuauSource implementation produced invalid Luau.",
                )
                .nodes()
                .clone(),
        )
    }

    /// Return the Luau source text of this block.
    pub fn to_source(&self) -> String {
        let ast = full_moon::parse("").unwrap().with_nodes(self.0.clone());
        ast.to_string()
    }

    /// Borrow the underlying `full_moon` AST block.
    pub fn block(&self) -> &full_moon::ast::Block {
        &self.0
    }

    /// Consume this block and return the underlying `full_moon` AST block.
    pub fn into_block(self) -> full_moon::ast::Block {
        self.0
    }
}

impl std::fmt::Display for LuauBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_source())
    }
}

// ── IntoLuauSource ───────────────────────────────────────────────────────────

/// Conversion to a Luau source fragment suitable for splicing into a
/// [`parse!`] interpolation site.
///
/// Every implementation **must** produce a string that is syntactically valid
/// in the expression position where `${}` appears. The built-in impls satisfy
/// this; custom impls that violate it will cause a runtime panic inside
/// `parse!`.
pub trait IntoLuauSource {
    fn into_luau_source(self) -> String;
}

impl IntoLuauSource for bool {
    fn into_luau_source(self) -> String {
        if self { "true".to_owned() } else { "false".to_owned() }
    }
}

impl IntoLuauSource for f64 {
    fn into_luau_source(self) -> String {
        // Luau doesn't have `inf` / `nan` as literals; fall back to math constants.
        if self.is_nan() {
            "0/0".to_owned()
        } else if self == f64::INFINITY {
            "math.huge".to_owned()
        } else if self == f64::NEG_INFINITY {
            "-math.huge".to_owned()
        } else {
            self.to_string()
        }
    }
}

impl IntoLuauSource for f32 {
    fn into_luau_source(self) -> String {
        (self as f64).into_luau_source()
    }
}

impl IntoLuauSource for i64 {
    fn into_luau_source(self) -> String { self.to_string() }
}

impl IntoLuauSource for u64 {
    fn into_luau_source(self) -> String { self.to_string() }
}

impl IntoLuauSource for i32 {
    fn into_luau_source(self) -> String { self.to_string() }
}

impl IntoLuauSource for u32 {
    fn into_luau_source(self) -> String { self.to_string() }
}

impl IntoLuauSource for usize {
    fn into_luau_source(self) -> String { self.to_string() }
}

impl IntoLuauSource for isize {
    fn into_luau_source(self) -> String { self.to_string() }
}

impl IntoLuauSource for &str {
    /// Produces a double-quoted Luau string literal with the standard escape
    /// sequences, so the value is safe in any expression context.
    fn into_luau_source(self) -> String {
        let mut out = String::with_capacity(self.len() + 2);
        out.push('"');
        for ch in self.chars() {
            match ch {
                '\\' => out.push_str("\\\\"),
                '"'  => out.push_str("\\\""),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '\0' => out.push_str("\\0"),
                c    => out.push(c),
            }
        }
        out.push('"');
        out
    }
}

impl IntoLuauSource for String {
    fn into_luau_source(self) -> String {
        self.as_str().into_luau_source()
    }
}

// ── LuauFragment ─────────────────────────────────────────────────────────────

/// A raw Luau source fragment for use in [`quote!`] interpolation slots.
///
/// Unlike the primitive [`IntoLuauSource`] impls which produce self-contained
/// expression literals (quoted strings, numbers, …), `LuauFragment` splices
/// its content **verbatim** into the surrounding source. This lets you build
/// sub-expressions, argument lists, type annotations, or any other partial
/// Luau syntax and interpolate them into a `quote!` block.
///
/// # Validation
///
/// The *surrounding* `quote!` structure is still validated at compile time
/// (with a placeholder identifier standing in for the slot). The fragment
/// content itself is not validated at compile time — it is your responsibility
/// to ensure it is syntactically correct in context. An invalid fragment will
/// cause a runtime panic inside `LuauBlock::__from_source`.
///
/// # Example
///
/// ```rust,ignore
/// let params = luau_quote::LuauFragment::raw("x: number, y: string");
/// let ret    = luau_quote::LuauFragment::raw("number");
///
/// let block = luau_quote::quote! {
///     local function add(${params}): ${ret}
///         return x + y
///     end
/// };
/// ```
#[derive(Debug, Clone)]
pub struct LuauFragment(String);

impl LuauFragment {
    /// Create a fragment from a raw Luau source string.
    ///
    /// The string is spliced verbatim into the surrounding `quote!` output.
    pub fn raw(src: impl Into<String>) -> Self {
        Self(src.into())
    }
}

impl IntoLuauSource for LuauFragment {
    /// Splices the fragment verbatim — no quoting or escaping applied.
    fn into_luau_source(self) -> String {
        self.0
    }
}
