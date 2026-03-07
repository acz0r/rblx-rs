use std::iter::Peekable;
use full_moon::{LuaVersion, ShortString, tokenizer::Symbol};
use litrs::Literal;
use proc_macro2::{Delimiter, TokenStream as TokenStream2, TokenTree};
use thiserror::Error;

#[derive(Debug, Clone)]
pub enum LuauToken {
    Identifier(ShortString),
    Number(ShortString),
    String(ShortString),
    Symbol(Symbol),
    Interpolate(TokenStream2),
}

impl LuauToken {
    pub fn identifier(ident: impl Into<ShortString>) -> Self {
        Self::Identifier(ident.into())
    }

    pub fn number(n: impl Into<ShortString>) -> Self {
        Self::Number(n.into())
    }

    pub fn string(s: impl Into<ShortString>) -> Self {
        Self::String(s.into())
    }
}

impl From<Symbol> for LuauToken {
    fn from(sym: Symbol) -> Self {
        Self::Symbol(sym)
    }
}

#[derive(Debug, Clone)]
pub struct LuauTokenStream(pub(crate) Vec<LuauToken>);

impl TryFrom<TokenStream2> for LuauTokenStream {
    type Error = LuauLexError;

    fn try_from(value: TokenStream2) -> Result<Self, Self::Error> {
        let mut tokens = Vec::new();
        let mut iter = value.into_iter().peekable();

        while let Some(tt) = iter.next() {
            match tt {
                TokenTree::Group(group) => lex_group(group, &mut tokens)?,
                TokenTree::Ident(ident) => lex_ident(ident, &mut tokens),
                TokenTree::Punct(punct) => lex_punct(punct, &mut iter, &mut tokens)?,
                TokenTree::Literal(literal) => lex_literal(literal, &mut tokens)?,
            }
        }

        Ok(LuauTokenStream(tokens))
    }
}

fn lex_group(group: proc_macro2::Group, tokens: &mut Vec<LuauToken>) -> Result<(), LuauLexError> {
    let delim = group.delimiter();
    let (open, close) = match delim {
        Delimiter::Parenthesis => (Symbol::LeftParen, Symbol::RightParen),
        Delimiter::Brace       => (Symbol::LeftBrace, Symbol::RightBrace),
        Delimiter::Bracket     => (Symbol::LeftBracket, Symbol::RightBracket),
        Delimiter::None        => return LuauLexError::unexpected_delimiter(delim),
    };
    let inner = LuauTokenStream::try_from(group.stream())?.0;

    tokens.push(open.into());
    tokens.extend(inner);
    tokens.push(close.into());

    Ok(())
}

fn lex_ident(ident: proc_macro2::Ident, tokens: &mut Vec<LuauToken>) {
    let ident_str = ident.to_string();
    let token = match Symbol::from_str(&ident_str, LuaVersion::luau()) {
        Some(sym) => sym.into(),
        None => LuauToken::identifier(ident_str),
    };
    tokens.push(token);
}

fn lex_punct(
    punct: proc_macro2::Punct,
    iter: &mut Peekable<impl Iterator<Item = TokenTree>>,
    tokens: &mut Vec<LuauToken>,
) -> Result<(), LuauLexError> {
    let c = punct.as_char();
    if c == '$' {
        match iter.next() {
            Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {
                tokens.push(LuauToken::Interpolate(g.stream()));
                return Ok(());
            }
            Some(_) => return LuauLexError::unexpected_token('{', '$'),
            None => return LuauLexError::unexpected_end_of_input('$'),
        }
    }

    // Detect `--` Luau line comment: two consecutive `-` on the same line.
    if c == '-' {
        if let Some(TokenTree::Punct(next)) = iter.peek() {
            if next.as_char() == '-' {
                let comment_line = punct.span().unwrap().start().line();
                iter.next(); // consume second `-`
                while let Some(tt) = iter.peek() {
                    let tt_line = match tt {
                        TokenTree::Group(g) => g.span().unwrap().start().line(),
                        TokenTree::Ident(i) => i.span().unwrap().start().line(),
                        TokenTree::Punct(p) => p.span().unwrap().start().line(),
                        TokenTree::Literal(l) => l.span().unwrap().start().line(),
                    };
                    if tt_line != comment_line {
                        break;
                    }
                    iter.next();
                }
                return Ok(());
            }
        }
    }

    // Combine two-char symbols only when joint (no whitespace between them).
    let combined = if punct.spacing() == proc_macro2::Spacing::Joint {
        if let Some(TokenTree::Punct(next)) = iter.peek() {
            let two_char = format!("{}{}", c, next.as_char());
            Symbol::from_str(&two_char, LuaVersion::luau())
        } else {
            None
        }
    } else {
        None
    };

    let token = if let Some(sym) = combined {
        iter.next();
        if sym == Symbol::TwoDots {
            if let Some(TokenTree::Punct(p)) = iter.peek() {
                if p.as_char() == '.' {
                    iter.next();
                    LuauToken::Symbol(Symbol::Ellipsis)
                } else {
                    LuauToken::Symbol(sym)
                }
            } else {
                LuauToken::Symbol(sym)
            }
        } else {
            LuauToken::Symbol(sym)
        }
    } else {
        let single = format!("{}", c);
        match Symbol::from_str(&single, LuaVersion::luau()) {
            Some(sym) => LuauToken::Symbol(sym),
            None => return LuauLexError::unexpected_character(c),
        }
    };

    tokens.push(token);
    Ok(())
}

fn lex_literal(
    literal: proc_macro2::Literal,
    tokens: &mut Vec<LuauToken>,
) -> Result<(), LuauLexError> {
    let lit_str = literal.to_string();
    let token = match Literal::parse(lit_str) {
        Ok(Literal::Integer(i)) => LuauToken::number(i.into_raw_input()),
        Ok(Literal::Float(f))   => LuauToken::number(f.into_raw_input()),
        Ok(Literal::String(s))  => LuauToken::string(s.value()),
        Ok(Literal::Char(c))    => LuauToken::string(c.value().to_string()),
        Ok(_) => return LuauLexError::unsupported_literal(literal.to_string()),
        Err(_) => return LuauLexError::invalid_literal(literal.to_string()),
    };
    tokens.push(token);
    Ok(())
}

#[derive(Debug, Error)]
pub enum LuauLexError {
    #[error("unexpected delimiter `{0:?}`")]
    UnexpectedDelimiter(Delimiter),
    #[error("unsupported literal `{0}`")]
    UnsupportedLiteral(String),
    #[error("invalid literal `{0}`")]
    InvalidLiteral(String),
    #[error("expected `{expected}` after `{after}`")]
    UnexpectedToken { expected: String, after: String },
    #[error("unexpected end of input after `{0}`")]
    UnexpectedEndOfInput(String),
    #[error("unexpected character `{0}`")]
    UnexpectedCharacter(char),
}

impl LuauLexError {
    pub fn unexpected_delimiter(delim: Delimiter) -> Result<(), Self> {
        Err(Self::UnexpectedDelimiter(delim))
    }
    pub fn unsupported_literal(lit: String) -> Result<(), Self> {
        Err(Self::UnsupportedLiteral(lit))
    }
    pub fn invalid_literal(lit: String) -> Result<(), Self> {
        Err(Self::InvalidLiteral(lit))
    }
    pub fn unexpected_token(expected: impl Into<String>, after: impl Into<String>) -> Result<(), Self> {
        Err(Self::UnexpectedToken { expected: expected.into(), after: after.into() })
    }
    pub fn unexpected_end_of_input(after: impl Into<String>) -> Result<(), Self> {
        Err(Self::UnexpectedEndOfInput(after.into()))
    }
    pub fn unexpected_character(ch: impl Into<char>) -> Result<(), Self> {
        Err(Self::UnexpectedCharacter(ch.into()))
    }
    #[allow(dead_code)]
    pub fn to_compile_error(self) -> proc_macro2::TokenStream {
        let msg = self.to_string();
        syn::Error::new(proc_macro2::Span::call_site(), msg).to_compile_error()
    }
}
