use proc_macro2::{Span, TokenStream as TokenStream2};
use thiserror::Error;

use crate::luau_lex::{LuauToken, LuauTokenStream};

#[derive(Debug, Error)]
pub enum LuauQuoteError {
    #[error("{0}")]
    Syn(#[from] syn::Error),
    #[error("{}", .0.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))]
    FullMoon(Vec<full_moon::Error>),
}

impl From<Vec<full_moon::Error>> for LuauQuoteError {
    fn from(errs: Vec<full_moon::Error>) -> Self {
        Self::FullMoon(errs)
    }
}

impl LuauQuoteError {
    pub fn to_compile_error(self) -> TokenStream2 {
        let msg = self.to_string();
        syn::Error::new(Span::call_site(), msg).to_compile_error()
    }
}

/// Serialize a token to its Luau source text, with spaces around alphabetic
/// keywords and identifiers so tokens never jam together.
fn token_to_str(token: &LuauToken) -> String {
    match token {
        LuauToken::Identifier(s) => format!(" {} ", s.as_str()),
        LuauToken::Number(s)     => format!(" {} ", s.as_str()),
        LuauToken::String(s)     => format!(" {:?} ", s.as_str()),
        LuauToken::Symbol(sym)   => {
            let s = sym.to_string();
            if s.starts_with(|c: char| c.is_alphabetic()) {
                format!(" {} ", s)
            } else {
                s
            }
        }
        LuauToken::Interpolate(_) => unreachable!(),
    }
}

/// `luau::comptime_parse!` — fully static, no interpolation.
///
/// Validates the exact source at compile time. No `${}` slots are allowed.
/// Emits a `LuauBlock` whose runtime construction is infallible (embedded
/// string literal already proven valid).
pub fn comptime_parse_impl(input: TokenStream2) -> Result<TokenStream2, LuauQuoteError> {
    let token_stream = LuauTokenStream::try_from(input)
        .map_err(|e| syn::Error::new(Span::call_site(), e.to_string()))?;

    let mut src = String::new();

    for token in token_stream.0 {
        match token {
            LuauToken::Interpolate(_) => {
                return Err(syn::Error::new(
                    Span::call_site(),
                    "interpolation (`${}`) is not allowed in luau::comptime_parse!; \
                     use luau::fragment! for interpolation",
                )
                .into());
            }
            other => src.push_str(&token_to_str(&other)),
        }
    }

    // Full compile-time validation of the exact source.
    full_moon::parse(&src).map_err(LuauQuoteError::from)?;

    Ok(quote::quote! {
        ::luau::LuauBlock::__from_source(#src)
    })
}

/// `luau::parse_file!` — load and fully validate a `.luau` file at compile time.
///
/// Accepts a single string literal path relative to the crate's
/// `CARGO_MANIFEST_DIR`. The file is read and validated by `full_moon` at
/// macro-expansion time. Changes to the file trigger recompilation via
/// `include_str!`. Returns a `LuauBlock`.
pub fn parse_file_impl(input: TokenStream2) -> Result<TokenStream2, LuauQuoteError> {
    let path_lit: syn::LitStr = syn::parse2(input).map_err(|_| {
        syn::Error::new(
            Span::call_site(),
            "parse_file! expects a single string literal path, e.g. parse_file!(\"script.luau\")",
        )
    })?;

    let rel_path = path_lit.value();
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|_| syn::Error::new(Span::call_site(), "CARGO_MANIFEST_DIR not set"))?;
    let full_path = std::path::Path::new(&manifest_dir).join(&rel_path);

    let src = std::fs::read_to_string(&full_path).map_err(|e| {
        syn::Error::new(
            Span::call_site(),
            format!("parse_file!: could not read '{}': {}", full_path.display(), e),
        )
    })?;

    // Compile-time validation.
    full_moon::parse(&src).map_err(LuauQuoteError::from)?;

    let abs = full_path.to_string_lossy().into_owned();
    Ok(quote::quote! {
        {
            // Registers the file as a compile-time dependency.
            const _SRC: &str = include_str!(#abs);
            ::luau::LuauBlock::__from_source(_SRC)
        }
    })
}

/// `luau::fragment!` — compile-time structural validation with runtime `${}` interpolation.
///
/// Placeholder identifiers stand in for `${}` slots during compile-time
/// validation. At runtime each slot value is converted via `IntoLuauSource`
/// and formatted into the template. Returns a `LuauFragment`.
pub fn fragment_impl(input: TokenStream2) -> Result<TokenStream2, LuauQuoteError> {
    let token_stream = LuauTokenStream::try_from(input)
        .map_err(|e| syn::Error::new(Span::call_site(), e.to_string()))?;

    let mut slot_exprs: Vec<TokenStream2> = Vec::new();
    let mut placeholder_src = String::new();
    let mut fmt_src = String::new();

    for token in token_stream.0 {
        match token {
            LuauToken::Interpolate(ts) => {
                let i = slot_exprs.len();
                slot_exprs.push(ts);
                let ph = format!(" __luauquote{}__ ", i);
                placeholder_src.push_str(&ph);
                fmt_src.push_str(" {} ");
            }
            other => {
                let s = token_to_str(&other);
                placeholder_src.push_str(&s);
                fmt_src.push_str(&s.replace('{', "{{").replace('}', "}}"));
            }
        }
    }

    // Compile-time structural validation (with placeholder idents for slots).
    full_moon::parse(&placeholder_src).map_err(LuauQuoteError::from)?;

    if slot_exprs.is_empty() {
        // Static fragment — no slots, source is the exact validated string.
        Ok(quote::quote! {
            ::luau::LuauFragment::raw(#placeholder_src)
        })
    } else {
        Ok(quote::quote! {
            ::luau::LuauFragment::raw(
                ::std::format!(
                    #fmt_src,
                    #(::luau::IntoLuauSource::into_luau_source(#slot_exprs)),*
                )
            )
        })
    }
}
