//! A parser and semantic highlighter for FDF (Frame Definition Files,
//! `UI\FrameDef\*.fdf`), the layouts of Warcraft III's interface. One
//! grammar for every statement: nothing in it knows a statement's or a
//! frame type's name, so files of any version, and statements the game
//! adds later, parse the same. Structured like the other language crates;
//! everything not FDF-specific comes from `parser-rs` (see its README).
//!
//! ```
//! let doc = fdf_rs::parse("Frame \"TEXT\" \"Title\" {\n    Width 0.1,\n}\n");
//! assert!(doc.errors.is_empty());
//! let frame = &doc.items[0];
//! assert_eq!(frame.name, "Frame");
//! assert_eq!(frame.strings().collect::<Vec<_>>(), ["TEXT", "Title"]);
//! assert_eq!(frame.children()[0].name, "Width");
//! ```

pub mod ast;
pub mod html;
pub mod lexer;
pub mod names;
pub mod parser;
pub mod printer;
pub mod semantic;
pub mod toc;

pub use ast::{Block, ColumnEncoding, Document, ParseError, Span, Statement, Value, ValueKind};
pub use html::render_html;
pub use names::{Named, paths, required, symbols};
pub use parser::parse;
pub use printer::{render_dot, render_tree};
pub use semantic::{encoded_semantic_tokens, semantic_tokens};
