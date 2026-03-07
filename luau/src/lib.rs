pub use luau_macros::{comptime_parse, fragment, parse_file};

#[doc(hidden)]
pub use full_moon;

// ── LuauParseError ───────────────────────────────────────────────────────────

/// Error returned by [`parse`] when the source is not valid Luau.
#[derive(Debug)]
pub struct LuauParseError(Vec<full_moon::Error>);

impl std::fmt::Display for LuauParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, e) in self.0.iter().enumerate() {
            if i > 0 { write!(f, "; ")?; }
            write!(f, "{e}")?;
        }
        Ok(())
    }
}

impl std::error::Error for LuauParseError {}

// ── LuauBlock ────────────────────────────────────────────────────────────────

/// A syntactically valid, complete Luau block.
///
/// Produced by [`comptime_parse!`], [`parse_file!`], or [`parse`]. The only
/// public paths to construct one are the macros (which validate at compile
/// time) and [`parse`] (which validates at runtime). The `#[doc(hidden)]`
/// `__from_source` constructor is exclusively called by macro-generated code.
#[derive(Debug, Clone)]
pub struct LuauBlock(full_moon::ast::Block);

impl LuauBlock {
    /// Called exclusively by `comptime_parse!`- and `parse_file!`-generated code.
    /// The source was already validated at compile time, so this is infallible.
    #[doc(hidden)]
    pub fn __from_source(src: &str) -> Self {
        Self(
            full_moon::parse(src)
                .expect("luau::comptime_parse!/parse_file!: internal error — source was validated at compile time")
                .nodes()
                .clone(),
        )
    }

    /// Return a [`LuauFragment`] containing this block's source, suitable for
    /// splicing into a [`fragment!`] interpolation site.
    pub fn as_fragment(&self) -> LuauFragment {
        LuauFragment::raw(self.to_source())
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

// ── parse() ──────────────────────────────────────────────────────────────────

/// Parse a [`LuauFragment`] at **runtime** into a [`LuauBlock`].
///
/// For source that is known at compile time, prefer [`comptime_parse!`] or
/// [`parse_file!`] which catch syntax errors at compile time.
pub fn parse(src: LuauFragment) -> Result<LuauBlock, LuauParseError> {
    full_moon::parse(&src.0)
        .map(|ast| LuauBlock(ast.nodes().clone()))
        .map_err(LuauParseError)
}

// ── LuauFragment ─────────────────────────────────────────────────────────────

/// A raw Luau source fragment for use in [`fragment!`] interpolation slots.
///
/// Unlike the primitive [`IntoLuauSource`] impls (which produce
/// self-contained expression literals), `LuauFragment` splices its content
/// **verbatim** into the surrounding source. This lets you interpolate
/// argument lists, sub-expressions, type annotations, or any other partial
/// Luau syntax — including a [`LuauBlock`] via [`LuauBlock::as_fragment`].
///
/// The *surrounding* `fragment!` structure is validated at compile time;
/// the fragment content itself is your responsibility. An invalid fragment
/// causes a runtime panic inside `fragment!`.
///
/// # Example
///
/// ```rust,ignore
/// let params = luau::LuauFragment::raw("x: number, y: string");
/// let block = luau::fragment! {
///     local function add(${params}): number
///         return x + y
///     end
/// };
/// ```
#[derive(Debug, Clone)]
pub struct LuauFragment(String);

impl LuauFragment {
    /// Create a fragment from a raw Luau source string, spliced verbatim.
    pub fn raw(src: impl Into<String>) -> Self {
        Self(src.into())
    }

    /// Return the raw source string of this fragment.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for LuauFragment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

// ── IntoLuauSource ───────────────────────────────────────────────────────────

/// Conversion to a Luau source fragment for use in [`fragment!`] `${}` slots.
///
/// Every implementation must produce a string that is syntactically valid in
/// the expression (or other) position where `${}` appears.
pub trait IntoLuauSource {
    fn into_luau_source(self) -> String;
}

impl IntoLuauSource for LuauFragment {
    fn into_luau_source(self) -> String { self.0 }
}

impl IntoLuauSource for bool {
    fn into_luau_source(self) -> String {
        if self { "true".to_owned() } else { "false".to_owned() }
    }
}

impl IntoLuauSource for f64 {
    fn into_luau_source(self) -> String {
        if self.is_nan() { "0/0".to_owned() }
        else if self == f64::INFINITY { "math.huge".to_owned() }
        else if self == f64::NEG_INFINITY { "-math.huge".to_owned() }
        else { self.to_string() }
    }
}

impl IntoLuauSource for f32 {
    fn into_luau_source(self) -> String { (self as f64).into_luau_source() }
}

impl IntoLuauSource for i64  { fn into_luau_source(self) -> String { self.to_string() } }
impl IntoLuauSource for u64  { fn into_luau_source(self) -> String { self.to_string() } }
impl IntoLuauSource for i32  { fn into_luau_source(self) -> String { self.to_string() } }
impl IntoLuauSource for u32  { fn into_luau_source(self) -> String { self.to_string() } }
impl IntoLuauSource for usize { fn into_luau_source(self) -> String { self.to_string() } }
impl IntoLuauSource for isize { fn into_luau_source(self) -> String { self.to_string() } }

impl IntoLuauSource for &str {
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
    fn into_luau_source(self) -> String { self.as_str().into_luau_source() }
}
