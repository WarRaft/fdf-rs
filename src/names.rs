//! What a file declares and what its strings name, by the shape of its
//! statements alone (no statement's name is looked at):
//!
//! - **A block declares a frame**: the last string of its header before
//!   the first bare word. `Frame "BACKDROP" "Name" INHERITS "Template" {`
//!   declares `Name` (`"BACKDROP"`, before it, is what it is: no name);
//!   `Texture "Icon" {` declares `Icon`; `Texture {` nothing.
//! - **A table declares keys**: a block at the top of the file with no
//!   values of its own (`StringList {`) declares each of its entries'
//!   names (`ACCEPT "Accept",` declares `ACCEPT`); their strings are text.
//! - **Every other string refers** to what's declared by its text: after
//!   a bare word in a block's header it **must** (`INHERITS "Template"`,
//!   [`required`]); anywhere else it may (`SetPoint TOPLEFT, "Parent",
//!   ...`, `ControlBackdrop "Name"`, `Text "ACCEPT"`), and a string that
//!   names nothing is just a string.
//!
//! Declarations and references are [`Occurrence`]s in [`Scope::Data`]:
//! matched by name across the files that see each other (the game reads
//! every frame file into one set of names). A string's occurrence is its
//! text, inside the quotes.

use crate::ast::{Document, Span, Statement, ValueKind};
use parser_rs::{Occurrence, Scope, SymbolKind};

/// A string value: its text and where the text is (inside the quotes).
#[derive(Debug, Clone, PartialEq)]
pub struct Named {
    pub text: String,
    pub span: Span,
}

/// The text of a quoted string: its span without the quotes.
fn inner(span: Span) -> Span {
    Span::new(span.start_line, span.start_col + 1, span.end_line, span.end_col.saturating_sub(1).max(span.start_col + 1))
}

/// A statement's header: its values before the first bare word, and the
/// index of the string among them it declares (blocks only).
fn declared(s: &Statement) -> Option<usize> {
    s.block.as_ref()?;
    let header = s.values.iter().position(|v| matches!(v.kind, ValueKind::Name(_))).unwrap_or(s.values.len());
    s.values[..header].iter().rposition(|v| matches!(v.kind, ValueKind::Str(_)))
}

fn occurrence(name: &str, span: Span, kind: SymbolKind, declaration: bool, parent: &str) -> Occurrence {
    Occurrence {
        name: name.to_string(),
        line: span.start_line,
        col: span.start_col,
        end_col: span.end_col,
        kind,
        declaration,
        scope: Scope::Data,
        namespace: parent.to_string(),
        qualifier: None,
        public: None,
    }
}

/// Is `s` a table (a top-level block with no values of its own)?
fn is_table(s: &Statement) -> bool {
    s.block.is_some() && s.values.is_empty()
}

fn walk(items: &[Statement], top: bool, parent: &str, out: &mut Vec<Occurrence>) {
    for s in items {
        let own = declared(s);
        let mut name = parent.to_string();
        for (i, v) in s.values.iter().enumerate() {
            let ValueKind::Str(text) = &v.kind else { continue };
            if text.is_empty() {
                continue;
            }
            match own {
                Some(d) if i == d => {
                    out.push(occurrence(text, inner(v.span), SymbolKind::Frame, true, parent));
                    name = text.clone();
                }
                // What the frame is (`"BACKDROP"`): not a name.
                Some(d) if i < d => {}
                _ => out.push(occurrence(text, inner(v.span), SymbolKind::Frame, false, parent)),
            }
        }
        if top && is_table(s) {
            for entry in s.children() {
                out.push(occurrence(&entry.name, entry.name_span, SymbolKind::Key, true, &s.name));
            }
            continue;
        }
        walk(s.children(), false, &name, out);
    }
}

/// Every declaration and reference in `doc`, in source order.
pub fn symbols(doc: &Document) -> Vec<Occurrence> {
    let mut out = Vec::new();
    walk(&doc.items, true, "", &mut out);
    out.sort_by_key(|o| (o.line, o.col));
    out
}

/// The strings that must name a frame: those after a bare word in a
/// block's header (`INHERITS "Template"`, `INHERITS WITHCHILDREN
/// "Template"`).
pub fn required(doc: &Document) -> Vec<Named> {
    doc.walk()
        .into_iter()
        .filter(|s| s.block.is_some())
        .flat_map(|s| {
            s.values
                .iter()
                .skip_while(|v| !matches!(v.kind, ValueKind::Name(_)))
                .filter_map(|v| match &v.kind {
                    ValueKind::Str(t) if !t.is_empty() => Some(Named { text: t.clone(), span: inner(v.span) }),
                    _ => None,
                })
        })
        .collect()
}

/// The strings that read as a file's path: a name with an extension
/// (`"UI\FrameDef\UI\EscMenuTemplates.fdf"`, `"Textures\Black32.blp"`),
/// without spaces.
pub fn paths(doc: &Document) -> Vec<Named> {
    doc.walk()
        .into_iter()
        .flat_map(|s| &s.values)
        .filter_map(|v| match &v.kind {
            ValueKind::Str(t) if is_path(t) => Some(Named { text: t.clone(), span: inner(v.span) }),
            _ => None,
        })
        .collect()
}

/// Does `text` read as a file's path: a name with an extension (letters
/// and digits, one to four), no spaces?
pub fn is_path(text: &str) -> bool {
    let file = text.rsplit(['\\', '/']).next().unwrap_or(text);
    let Some((stem, ext)) = file.rsplit_once('.') else { return false };
    !stem.is_empty()
        && (1..=4).contains(&ext.len())
        && ext.chars().all(|c| c.is_ascii_alphanumeric())
        && ext.chars().any(|c| c.is_ascii_alphabetic())
        && !text.contains(char::is_whitespace)
}

#[cfg(test)]
#[path = "names.test.rs"]
mod tests;
