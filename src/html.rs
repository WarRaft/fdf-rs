use crate::ast::Document;
use crate::printer::build_tree;
use crate::semantic::document_tokens;

/// Renders a self-contained HTML page that visualizes a parsed document
/// next to its source, colored from the same semantic tokens the editor
/// gets; see [`parser_rs::html`].
pub fn render_html(doc: &Document, source: &str, title: &str) -> String {
    let source = source.strip_prefix('\u{FEFF}').unwrap_or(source);
    parser_rs::render_html_tokens(&build_tree(doc), source, title, &document_tokens(doc, source))
}
