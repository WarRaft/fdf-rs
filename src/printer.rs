use crate::ast::*;
pub use parser_rs::Node;

fn value(v: &Value) -> String {
    match &v.kind {
        ValueKind::Str(s) => format!("{s:?}"),
        ValueKind::Number(n) => n.to_string(),
        ValueKind::Name(s) => s.clone(),
    }
}

fn statement(s: &Statement) -> Node {
    let label = std::iter::once(s.name.clone()).chain(s.values.iter().map(value)).collect::<Vec<_>>().join(" ");
    match &s.block {
        Some(b) => Node::with_children(label, b.items.iter().map(statement).collect()).tag("decl", Some(s.span)),
        None => Node::leaf(label).tag("stmt", Some(s.span)),
    }
}

/// Builds a visualizable tree out of a parsed document: its statements,
/// a block's inside each.
pub fn build_tree(doc: &Document) -> Node {
    Node::with_children("Document", doc.items.iter().map(statement).collect()).tag("root", None)
}

/// Renders the document as an indented tree.
pub fn render_tree(doc: &Document) -> String {
    parser_rs::render_tree(&build_tree(doc))
}

/// Renders the document as a Graphviz DOT graph.
pub fn render_dot(doc: &Document) -> String {
    parser_rs::render_dot(&build_tree(doc))
}
