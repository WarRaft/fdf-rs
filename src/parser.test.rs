use super::*;

fn names(items: &[Statement]) -> Vec<&str> {
    items.iter().map(|s| s.name.as_str()).collect()
}

#[test]
fn statements_values_and_blocks() {
    let doc = parse(concat!(
        "IncludeFile \"UI\\FrameDef\\UI\\EscMenuTemplates.fdf\",\n",
        "Frame \"BACKDROP\" \"B\" INHERITS WITHCHILDREN \"T\" {\n",
        "    DecorateFileNames,\n",
        "    BackdropBackgroundInsets 0.005 0.005 0.005 0.005,\n",
        "    ButtonPushedTextOffset 0.002f -0.002f,\n",
        "    SetPoint TOPLEFT, \"Parent\", TOPLEFT, 0.0, -0.03,\n",
        "    Texture { File \"x\", }\n",
        "}\n",
    ));
    assert_eq!(doc.errors, vec![]);
    assert_eq!(names(&doc.items), ["IncludeFile", "Frame"]);
    assert_eq!(doc.items[0].strings().collect::<Vec<_>>(), ["UI\\FrameDef\\UI\\EscMenuTemplates.fdf"]);
    let frame = &doc.items[1];
    assert_eq!(names(frame.children()), ["DecorateFileNames", "BackdropBackgroundInsets", "ButtonPushedTextOffset", "SetPoint", "Texture"]);
    assert_eq!(frame.values[2].kind, ValueKind::Name("INHERITS".into()));
    let offset = &frame.children()[2];
    assert_eq!(offset.values[1].kind, ValueKind::Number(-0.002));
    assert_eq!((offset.values[1].span.start_col, offset.values[1].span.end_col), (35, 42));
    let point = &frame.children()[3];
    assert_eq!(point.values.len(), 5);
    assert_eq!(point.values[4].kind, ValueKind::Number(-0.03));
    assert_eq!(names(frame.children()[4].children()), ["File"]);
    assert_eq!(frame.span, Span::new(2, 1, 8, 2));
}

#[test]
fn a_block_may_open_on_the_next_line() {
    let doc = parse("StringList\n{\n    KEY \"Value\",\n},\n");
    assert_eq!(doc.errors, vec![]);
    assert_eq!(names(doc.items[0].children()), ["KEY"]);
}

#[test]
fn a_missing_comma_is_an_error_and_parsing_goes_on() {
    let doc = parse("Frame \"A\" \"B\" {\n    Width 0.1\n    Height 0.2,\n}\n");
    assert_eq!(doc.errors.len(), 1);
    assert_eq!(doc.errors[0].message, "expected ',' at the end of 'Width'");
    assert_eq!((doc.errors[0].line, doc.errors[0].col), (2, 11));
    assert_eq!(names(doc.items[0].children()), ["Width", "Height"]);
}

#[test]
fn braces_out_of_place() {
    let doc = parse("}\nFrame \"A\" {\n    Width 0.1,\n");
    let messages: Vec<&str> = doc.errors.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages, ["'}' without a '{' before it", "'{' isn't closed: '}' missing"]);
    assert_eq!(names(doc.items[0].children()), ["Width"]);
}

#[test]
fn stray_tokens_never_stall() {
    let doc = parse(", , 1 \"x\"\nWidth - ,\n");
    assert_eq!(doc.errors.len(), 5);
    assert_eq!(names(&doc.items), ["Width"]);
}
