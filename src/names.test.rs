use super::*;
use crate::parse;

fn show(o: &Occurrence) -> String {
    format!("{}{} {}:{}-{} {} in '{}'", if o.declaration { "+" } else { "" }, o.name, o.line, o.col, o.end_col, o.kind.as_str(), o.namespace)
}

#[test]
fn declarations_and_references_by_shape() {
    let doc = parse(concat!(
        "StringList {\n",
        "    OK \"Okay\",\n",
        "}\n",
        "Frame \"BACKDROP\" \"Back\" {\n",
        "}\n",
        "Frame \"GLUETEXTBUTTON\" \"Button\" INHERITS WITHCHILDREN \"Template\" {\n",
        "    ControlBackdrop \"Back\",\n",
        "    Texture {\n",
        "        File \"Black32.blp\",\n",
        "    }\n",
        "    String \"Label\" {\n",
        "        Text \"OK\",\n",
        "        SetPoint TOPLEFT, \"Button\", TOPLEFT, 0, 0,\n",
        "    }\n",
        "}\n",
    ));
    let got: Vec<String> = symbols(&doc).iter().map(show).collect();
    assert_eq!(
        got,
        [
            "+OK 2:5-7 key in 'StringList'",
            "+Back 4:19-23 frame in ''",
            "+Button 6:25-31 frame in ''",
            "Template 6:56-64 frame in ''",
            "Back 7:22-26 frame in 'Button'",
            "Black32.blp 9:15-26 frame in 'Button'",
            "+Label 11:13-18 frame in 'Button'",
            "OK 12:15-17 frame in 'Label'",
            "Button 13:28-34 frame in 'Label'",
        ]
    );
    let required: Vec<String> = required(&doc).into_iter().map(|n| n.text).collect();
    assert_eq!(required, ["Template"]);
    let paths: Vec<String> = paths(&doc).into_iter().map(|n| n.text).collect();
    assert_eq!(paths, ["Black32.blp"]);
}

#[test]
fn what_reads_as_a_path() {
    for yes in ["UI\\FrameDef\\UI\\EscMenuTemplates.fdf", "Textures/Black32.blp", "a.mdx"] {
        assert!(is_path(yes), "{yes}");
    }
    for no in ["EscMenuButtonTemplate", "Resources (%s)", "1.5", ".fdf", "Wait for it...", "a.b c.fdf"] {
        assert!(!is_path(no), "{no}");
    }
}
