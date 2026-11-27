//! Reads the lexer's tokens into a [`Document`]. One rule for every
//! statement, whatever its name (nothing here knows `Frame` from
//! `Width`):
//!
//! ```text
//! statement = name value* ( "," | block ","? )
//! value     = string | number | name       (separated by spaces or ",")
//! block     = "{" statement* "}"
//! ```
//!
//! A statement's values are on its name's line. A `,` there separates
//! two values, and ends the statement when nothing of it follows on the
//! line (the line ends, or `}` comes): `SetPoint TOPLEFT, "Parent",
//! TOPLEFT, 0.0, 0.0,` is one statement, `A, B,` on one line too (`A`
//! with the value `B`). A block's `{` may stand on the next line.
//!
//! Tolerant: a problem is an error in the document and parsing goes on,
//! always moving forward.

use crate::ast::*;
use crate::lexer::tokenize;
use parser_rs::{Punct, Token, TokenKind as K};

fn span(t: &Token<K>) -> Span {
    t.span()
}

fn error(message: impl Into<String>, at: Span) -> ParseError {
    ParseError { message: message.into(), line: at.start_line, col: at.start_col, end_col: at.end_col.max(at.start_col + 1) }
}

struct P<'a> {
    toks: &'a [Token<K>],
    i: usize,
    errors: Vec<ParseError>,
}

impl P<'_> {
    fn peek(&self) -> &Token<K> {
        &self.toks[self.i.min(self.toks.len() - 1)]
    }

    fn nth(&self, n: usize) -> &Token<K> {
        &self.toks[(self.i + n).min(self.toks.len() - 1)]
    }

    fn advance(&mut self) -> Token<K> {
        let t = self.peek().clone();
        if self.i < self.toks.len() - 1 {
            self.i += 1;
        }
        t
    }

    /// Statements up to `}` (inside a block: `open` is its `{`) or the end.
    fn items(&mut self, open: Option<Span>) -> (Vec<Statement>, Option<Span>) {
        let mut items = Vec::new();
        loop {
            let t = self.peek().clone();
            match &t.kind {
                K::Eof => {
                    if let Some(open) = open {
                        self.errors.push(error("'{' isn't closed: '}' missing", open));
                    }
                    return (items, None);
                }
                K::Punct(Punct::RBrace) => {
                    self.advance();
                    if open.is_some() {
                        return (items, Some(span(&t)));
                    }
                    self.errors.push(error("'}' without a '{' before it", span(&t)));
                }
                K::Ident(_) => items.push(self.statement()),
                other => {
                    self.advance();
                    self.errors.push(error(format!("expected a statement's name, found {other}"), span(&t)));
                }
            }
        }
    }

    fn statement(&mut self) -> Statement {
        let head = self.advance();
        let K::Ident(name) = &head.kind else { unreachable!("a statement starts with a name") };
        let line = head.line;
        let mut values = Vec::new();
        let mut end = span(&head);
        let mut block = None;
        let mut ended = false;
        loop {
            let t = self.peek().clone();
            let here = t.line == line;
            match &t.kind {
                K::Str(_) | K::Int(_) | K::Real(_) | K::Ident(_) if here => {
                    self.advance();
                    values.push(value(&t, None));
                    end = span(&t);
                }
                // A sign right before its number.
                K::Punct(Punct::Minus | Punct::Plus)
                    if here && matches!(self.nth(1).kind, K::Int(_) | K::Real(_)) && self.nth(1).line == line && self.nth(1).col == t.end_col =>
                {
                    self.advance();
                    let n = self.advance();
                    values.push(value(&n, Some(&t)));
                    end = Span::new(t.line, t.col, n.line, n.end_col);
                }
                K::Punct(Punct::Comma) if here => {
                    self.advance();
                    end = span(&t);
                    let next = self.peek();
                    if next.line != line || matches!(next.kind, K::Punct(Punct::RBrace) | K::Eof) {
                        ended = true;
                        break;
                    }
                }
                K::Punct(Punct::LBrace) => {
                    self.advance();
                    let open = span(&t);
                    let (items, close) = self.items(Some(open));
                    end = close.unwrap_or_else(|| items.last().map_or(open, |s: &Statement| s.span));
                    block = Some(Block { open, items, close });
                    // A `,` after the `}` is fine.
                    if let Some(close) = close
                        && self.peek().kind == K::Punct(Punct::Comma)
                        && self.peek().line == close.end_line
                    {
                        end = span(&self.advance());
                    }
                    ended = true;
                    break;
                }
                _ if here && !matches!(t.kind, K::Punct(Punct::RBrace) | K::Eof) => {
                    self.advance();
                    self.errors.push(error(format!("unexpected {} in '{name}'", t.kind), span(&t)));
                }
                _ => break,
            }
        }
        if !ended {
            self.errors.push(error(format!("expected ',' at the end of '{name}'"), end));
        }
        Statement {
            name: name.clone(),
            name_span: span(&head),
            values,
            block,
            span: Span::new(head.line, head.col, end.end_line, end.end_col),
        }
    }
}

fn value(t: &Token<K>, sign: Option<&Token<K>>) -> Value {
    let negative = sign.is_some_and(|s| s.kind == K::Punct(Punct::Minus));
    let kind = match &t.kind {
        K::Str(s) => ValueKind::Str(s.clone()),
        K::Ident(s) => ValueKind::Name(s.clone()),
        K::Int(n) => ValueKind::Number(if negative { -(*n as f64) } else { *n as f64 }),
        K::Real(n) => ValueKind::Number(if negative { -n } else { *n }),
        _ => unreachable!("a value token"),
    };
    let start = sign.unwrap_or(t);
    Value { kind, span: Span::new(start.line, start.col, t.end_line, t.end_col) }
}

/// Parses FDF source; a leading byte-order mark is skipped.
pub fn parse(src: &str) -> Document {
    let src = src.strip_prefix('\u{FEFF}').unwrap_or(src);
    let lexed = tokenize(src);
    let mut p = P { toks: &lexed.tokens, i: 0, errors: lexed.errors };
    let (items, _) = p.items(None);
    let mut errors = p.errors;
    errors.sort_by_key(|e| (e.line, e.col));
    Document { items, errors, comments: lexed.comments }
}

#[cfg(test)]
#[path = "parser.test.rs"]
mod tests;
