use super::*;

#[test]
fn a_path_a_line() {
    let toc = parse("UI\\FrameDef\\A.fdf\r\n\r\n  war3mapImported\\B.fdf \r\n");
    let got: Vec<(&str, usize, usize, usize)> = toc.files.iter().map(|f| (f.text.as_str(), f.span.start_line, f.span.start_col, f.span.end_col)).collect();
    assert_eq!(got, [("UI\\FrameDef\\A.fdf", 1, 1, 18), ("war3mapImported\\B.fdf", 3, 3, 24)]);
    assert!(lint(&toc).is_empty());
}

#[test]
fn the_last_line_without_a_break() {
    let toc = parse("A.fdf\nB.fdf");
    assert_eq!(toc.unterminated, Some(Span::new(2, 1, 2, 6)));
    let d = lint(&toc);
    assert_eq!((d.len(), d[0].rule, d[0].line), (1, rule::TOC_LAST_LINE, 2));
    // Spaces after the last break are no line of it.
    assert!(lint(&parse("A.fdf\n  ")).is_empty());
}

#[test]
fn a_lone_carriage_return_ends_a_line() {
    let toc = parse("A.fdf\rB.fdf\r");
    let lines: Vec<usize> = toc.files.iter().map(|f| f.span.start_line).collect();
    assert_eq!(lines, [1, 2]);
    assert!(toc.unterminated.is_none());
}
