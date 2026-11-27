use super::*;

#[test]
fn colors_come_from_a_statements_shape() {
    let got: Vec<(usize, usize, usize, T)> =
        semantic_tokens("// c\nFrame \"T\" \"N\" INHERITS {\n    SetPoint TOPLEFT, -0.5f,\n}\n")
            .into_iter()
            .map(|t| (t.line, t.start_col, t.end_col, t.ty))
            .collect();
    assert_eq!(
        got,
        vec![
            (1, 1, 5, T::Comment),
            (2, 1, 6, T::Keyword),
            (2, 7, 10, T::String),
            (2, 11, 14, T::String),
            (2, 15, 23, T::EnumMember),
            (2, 24, 25, T::Operator),
            (3, 5, 13, T::Property),
            (3, 14, 21, T::EnumMember),
            (3, 23, 28, T::Number),
            (4, 1, 2, T::Operator),
        ]
    );
}
