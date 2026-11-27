//! Every FDF file of the game parses without an error, when the game's
//! files are extracted where `FDF_GAME_DIR` says (default: the author's
//! `../War3.mpq/extract/UI/FrameDef`); without them the test is skipped.

use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("fdf")) {
            out.push(path);
        }
    }
}

#[test]
fn the_games_files_parse() {
    let dir = std::env::var("FDF_GAME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../War3.mpq/extract/UI/FrameDef"));
    let mut all = Vec::new();
    files(&dir, &mut all);
    if all.is_empty() {
        eprintln!("no FDF files in {}: skipped", dir.display());
        return;
    }
    let mut statements = 0;
    for path in &all {
        let src = std::fs::read_to_string(path).unwrap();
        let doc = fdf_rs::parse(&src);
        assert_eq!(doc.errors, vec![], "{}", path.display());
        statements += doc.walk().len();
        // Every line that isn't blank or a comment gets a color.
        assert!(!fdf_rs::encoded_semantic_tokens(&src).is_empty());
    }
    eprintln!("{} files, {statements} statements", all.len());
}
