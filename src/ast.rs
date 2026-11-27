//! The FDF document: statements, some with a block of statements.
//!
//! The grammar is the same for every statement, whatever its name; see
//! the crate's README.

pub use parser_rs::{ColumnEncoding, ParseError, Span};

/// A parsed file. Parsing never fails as a whole: a problem is recorded
/// in `errors` and the rest still parses.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Document {
    pub items: Vec<Statement>,
    /// Lexical and grammar errors, in source order.
    pub errors: Vec<ParseError>,
    /// Every comment's span (block comments may span lines).
    pub comments: Vec<Span>,
}

/// `Name value value, ...` or `Name value ... { statements }`.
#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub name: String,
    pub name_span: Span,
    pub values: Vec<Value>,
    pub block: Option<Block>,
    /// From the name to its `,` or its block's `}` (or the last thing it
    /// has, when that's missing).
    pub span: Span,
}

/// `{ ... }` after a statement's values.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub open: Span,
    pub items: Vec<Statement>,
    /// `None` when the file ends before it.
    pub close: Option<Span>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Value {
    pub kind: ValueKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValueKind {
    /// `"..."`, as written (no escapes).
    Str(String),
    /// `0.005`, `-0.002f`, `1`: the sign included.
    Number(f64),
    /// A bare word: `TOPLEFT`, `INHERITS`, `WITHCHILDREN`.
    Name(String),
}

impl Statement {
    /// The statements of its block, none without one.
    pub fn children(&self) -> &[Statement] {
        self.block.as_ref().map_or(&[], |b| &b.items)
    }

    /// Its string values, in order: a `Frame`'s type and name, an
    /// `IncludeFile`'s path ...
    pub fn strings(&self) -> impl Iterator<Item = &str> {
        self.values.iter().filter_map(|v| match &v.kind {
            ValueKind::Str(s) => Some(s.as_str()),
            _ => None,
        })
    }
}

impl Document {
    /// Every statement, depth first, parents before their children.
    pub fn walk(&self) -> Vec<&Statement> {
        fn go<'a>(items: &'a [Statement], out: &mut Vec<&'a Statement>) {
            for s in items {
                out.push(s);
                go(s.children(), out);
            }
        }
        let mut out = Vec::new();
        go(&self.items, &mut out);
        out
    }
}
