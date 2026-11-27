//! FDF's lexical rules, as a [`LexSpec`] for the shared lexer. No
//! keywords: every word is an identifier (`Frame`, `INHERITS`, `TOPLEFT`
//! alike), and what a word means is up to the program that reads the
//! file, never to the grammar. Strings hold no escapes (they are file
//! paths: `"UI\FrameDef\UI\EscMenuTemplates.fdf"`), numbers may carry a
//! float suffix (`0.002f`), and the only punctuation is `,` `{` `}` and
//! the signs of numbers.

use parser_rs::lexer::{LexSpec, Lexed, tokenize_lossy};
use parser_rs::{NumberSpec, Punct};

pub const SPEC: LexSpec = LexSpec {
    block_comment: Some(("/*", "*/")),
    puncts: &[Punct::Comma, Punct::LBrace, Punct::RBrace, Punct::Minus, Punct::Plus],
    numbers: NumberSpec { leading_dot: true, float_suffix: true, trailing_dot: true, ..LexSpec::BASE.numbers },
    raw_strings: true,
    ..LexSpec::BASE
};

/// Lexes `src` (without a byte-order mark) tolerantly: every token that
/// lexes, the comments, the errors.
pub fn tokenize(src: &str) -> Lexed {
    tokenize_lossy(src, &SPEC)
}

#[cfg(test)]
#[path = "lexer.test.rs"]
mod tests;
