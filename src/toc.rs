//! `.toc` files: the lists of frame files the game loads
//! (`UI\FrameDef\FrameDef.toc`, a map's own through `BlzLoadTOCFile`):
//! one file's path a line, blank lines skipped.
//!
//! The game doesn't read a last line without a line break after it:
//! [`lint`] says so (`toc-last-line`).

use crate::names::Named;
use parser_rs::semantic;
use parser_rs::{Diagnostic, Modifiers, SemanticToken, SemanticType, Span, rule};

/// A parsed `.toc` file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Toc {
    /// Each line's path, as written (spaces around it out), and where.
    pub files: Vec<Named>,
    /// The last path, when no line break follows it.
    pub unterminated: Option<Span>,
}

/// Parses a `.toc` file (a leading byte-order mark skipped). Never fails.
pub fn parse(src: &str) -> Toc {
    let src = src.strip_prefix('\u{FEFF}').unwrap_or(src);
    let mut toc = Toc::default();
    for (i, raw) in src.split('\n').enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        let start = line.chars().take_while(|c| c.is_whitespace()).count() + 1;
        let span = Span::new(i + 1, start, i + 1, start + text.chars().count());
        toc.files.push(Named { text: text.to_string(), span });
    }
    if !src.ends_with('\n') {
        toc.unterminated = toc.files.last().filter(|f| f.span.start_line == src.split('\n').count()).map(|f| f.span);
    }
    toc
}

/// `toc-last-line`: a last path the game won't read.
pub fn lint(toc: &Toc) -> Vec<Diagnostic> {
    toc.unterminated
        .map(|span| {
            let message = "the game doesn't read the last line without a line break after it: end the file with an empty line";
            Diagnostic::warning(rule::TOC_LAST_LINE, message, span.start_line).at(span)
        })
        .into_iter()
        .collect()
}

/// Each path: `string`.
pub fn semantic_tokens(src: &str) -> Vec<SemanticToken> {
    parse(src).files.iter().map(|f| SemanticToken::new(f.span.start_line, f.span.start_col, f.span.end_col, SemanticType::String, Modifiers::NONE)).collect()
}

/// [`semantic_tokens`] in the editor's wire format.
pub fn encoded_semantic_tokens(src: &str) -> Vec<u32> {
    semantic::encode(semantic_tokens(src), src.strip_prefix('\u{FEFF}').unwrap_or(src))
}

#[cfg(test)]
#[path = "toc.test.rs"]
mod tests;
