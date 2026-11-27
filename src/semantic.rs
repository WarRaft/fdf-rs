//! Semantic highlighting for FDF, from the tolerant parse (it never
//! fails, so a broken file is still colored) and by a statement's shape,
//! never its name:
//!
//! - a statement with a block (`Frame`, `StringList`, `Texture`):
//!   `keyword`; one without (`Width`, `SetPoint`, a string's key):
//!   `property`;
//! - strings: `string`; numbers, their sign included: `number`; bare
//!   words among the values (`TOPLEFT`, `INHERITS`): `enumMember`;
//! - braces: `operator`; comments: `comment`.

use crate::ast::{Document, Statement, ValueKind};
use crate::parser::parse;
use parser_rs::semantic::{self, comment_tokens};
use parser_rs::{Modifiers, SemanticToken, SemanticType as T, Span};

fn token(s: Span, ty: T) -> SemanticToken {
    SemanticToken::new(s.start_line, s.start_col, s.end_col, ty, Modifiers::NONE)
}

fn statement(s: &Statement, out: &mut Vec<SemanticToken>) {
    out.push(token(s.name_span, if s.block.is_some() { T::Keyword } else { T::Property }));
    for v in &s.values {
        let ty = match v.kind {
            ValueKind::Str(_) => T::String,
            ValueKind::Number(_) => T::Number,
            ValueKind::Name(_) => T::EnumMember,
        };
        out.push(token(v.span, ty));
    }
    if let Some(b) = &s.block {
        out.push(token(b.open, T::Operator));
        for c in &b.items {
            statement(c, out);
        }
        if let Some(close) = b.close {
            out.push(token(close, T::Operator));
        }
    }
}

/// Every semantic token of a parsed `doc` of `src`, in source order.
pub fn document_tokens(doc: &Document, src: &str) -> Vec<SemanticToken> {
    let mut out = comment_tokens(&doc.comments, src);
    for s in &doc.items {
        statement(s, &mut out);
    }
    out.sort_by_key(|t| (t.line, t.start_col));
    out
}

/// Every semantic token in `src`, unencoded.
pub fn semantic_tokens(src: &str) -> Vec<SemanticToken> {
    let src = src.strip_prefix('\u{FEFF}').unwrap_or(src);
    document_tokens(&parse(src), src)
}

/// [`semantic_tokens`] in the editor's wire format.
pub fn encoded_semantic_tokens(src: &str) -> Vec<u32> {
    semantic::encode(semantic_tokens(src), src)
}

#[cfg(test)]
#[path = "semantic.test.rs"]
mod tests;
