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

/// One line of the game's dump or of ours, as tokens to compare: `,`
/// dropped (where the game's statements end, it reads them as we do when
/// the rest is the same), numbers as the f32 the game keeps.
fn normal(line: &str) -> String {
    let mut out = Vec::new();
    let mut rest = line.trim();
    while !rest.is_empty() {
        let token = if let Some(s) = rest.strip_prefix('"') {
            let end = s.find('"').map_or(s.len(), |e| e + 1);
            let (t, r) = rest.split_at(end + 1);
            rest = r;
            t.to_string()
        } else {
            let end = rest.find([' ', ',']).unwrap_or(rest.len()).max(1);
            let (t, r) = rest.split_at(end);
            rest = r;
            t.parse::<f32>().map_or(t.to_string(), |n| n.to_string())
        };
        rest = rest.trim_start();
        if token != "," {
            out.push(token);
        }
    }
    out.join(" ")
}

fn ours(items: &[fdf_rs::Statement], out: &mut Vec<String>) {
    for s in items {
        let mut line = vec![s.name.clone()];
        for v in &s.values {
            line.push(match &v.kind {
                fdf_rs::ValueKind::Str(t) => format!("\"{t}\""),
                fdf_rs::ValueKind::Number(n) => (*n as f32).to_string(),
                fdf_rs::ValueKind::Name(n) => n.clone(),
            });
        }
        if let Some(b) = &s.block {
            line.push("{".into());
            out.push(line.join(" "));
            ours(&b.items, out);
            out.push("}".into());
        } else {
            out.push(line.join(" "));
        }
    }
}

/// What the game reads of each of its files (`wc3-run fdf` with
/// `WC3RUN_FDF_DUMP=1`, its output where `FDF_GAME_DUMP` says, the files
/// it read extracted where `FDF_GAME_DIR` says) is what we parse of them.
#[test]
fn the_game_reads_what_we_parse() {
    let (Ok(dump), Ok(dir)) = (std::env::var("FDF_GAME_DUMP"), std::env::var("FDF_GAME_DIR")) else {
        eprintln!("FDF_GAME_DUMP and FDF_GAME_DIR not set: skipped");
        return;
    };
    let dump = std::fs::read_to_string(dump).unwrap();
    // UI\FrameDef's top: the files are named from it.
    let top = Path::new(&dir).parent().and_then(Path::parent).unwrap().to_path_buf();
    let mut files: Vec<(String, Vec<String>)> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for line in dump.lines() {
        if let Some(name) = line.strip_prefix("// file ") {
            open.push(files.len());
            files.push((name.to_string(), Vec::new()));
        } else if line == "// end of file" {
            open.pop();
        } else if let Some(&f) = open.last() {
            assert!(!line.trim_start().starts_with("//"), "the game said: {line}");
            files[f].1.push(normal(line));
        }
    }
    assert_eq!(files.len(), 76);
    let mut differ = Vec::new();
    for (name, game) in &files {
        let path = top.join(name.replace('\\', "/"));
        let src = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let doc = fdf_rs::parse(&String::from_utf8_lossy(&src));
        let mut mine = Vec::new();
        ours(&doc.items, &mut mine);
        let mine: Vec<String> = mine.iter().map(|l| normal(l)).collect();
        if let Some(i) = (0..game.len().max(mine.len())).find(|&i| game.get(i) != mine.get(i)) {
            differ.push(format!("{name}: line {i}: game {:?}, ours {:?}", game.get(i), mine.get(i)));
        }
    }
    assert_eq!(differ, Vec::<String>::new());
    eprintln!("{} files read the same", files.len());
}
