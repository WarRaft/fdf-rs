use super::*;
use parser_rs::TokenKind as K;

#[test]
fn words_strings_numbers_and_punctuation() {
    let kinds: Vec<K> = tokenize("Frame \"UI\\Path\" INHERITS { Width 0.002f -1, }")
        .tokens
        .into_iter()
        .map(|t| t.kind)
        .collect();
    assert_eq!(
        kinds,
        vec![
            K::Ident("Frame".into()),
            K::Str("UI\\Path".into()),
            K::Ident("INHERITS".into()),
            K::Punct(Punct::LBrace),
            K::Ident("Width".into()),
            K::Real(0.002),
            K::Punct(Punct::Minus),
            K::Int(1),
            K::Punct(Punct::Comma),
            K::Punct(Punct::RBrace),
            K::Eof,
        ]
    );
}

#[test]
fn comments_and_errors() {
    let lexed = tokenize("/* a\n b */ // c\nX \"open\n");
    assert_eq!(lexed.comments.len(), 2);
    assert_eq!(lexed.errors.len(), 1);
    assert_eq!(lexed.errors[0].message, "unterminated string literal");
}
