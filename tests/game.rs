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
    let mut declared = std::collections::HashSet::new();
    let mut required = Vec::new();
    for path in &all {
        let src = std::fs::read_to_string(path).unwrap();
        let doc = fdf_rs::parse(&src);
        assert_eq!(doc.errors, vec![], "{}", path.display());
        statements += doc.walk().len();
        declared.extend(fdf_rs::symbols(&doc).into_iter().filter(|o| o.declaration).map(|o| o.name));
        required.extend(fdf_rs::required(&doc).into_iter().map(|n| (path.clone(), n)));
        // Every line that isn't blank or a comment gets a color.
        assert!(!fdf_rs::encoded_semantic_tokens(&src).is_empty());
    }
    // Every `INHERITS "Template"` names a frame of the game's files.
    let missing: Vec<String> =
        required.iter().filter(|(_, n)| !declared.contains(&n.text)).map(|(p, n)| format!("{}:{}: {}", p.display(), n.span.start_line, n.text)).collect();
    assert_eq!(missing, Vec::<String>::new());
    // The game's list: each line one of its files, the last one read.
    let toc = fdf_rs::toc::parse(&std::fs::read_to_string(dir.join("FrameDef.toc")).unwrap());
    let top = dir.parent().and_then(Path::parent).expect("UI\\FrameDef's top");
    let lower = |p: &Path| p.to_string_lossy().replace('\\', "/").to_lowercase();
    let unlisted: Vec<&str> = toc.files.iter().map(|f| f.text.as_str()).filter(|f| !all.iter().any(|p| lower(p) == lower(&top.join(f.replace('\\', "/"))))).collect();
    assert_eq!(unlisted, Vec::<&str>::new());
    assert!(fdf_rs::toc::lint(&toc).is_empty());
    eprintln!("{} files, {statements} statements, {} names, {} inherited, {} listed", all.len(), declared.len(), required.len(), toc.files.len());
}
