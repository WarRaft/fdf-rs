use std::env;
use std::fs;
use std::process::ExitCode;

use fdf_rs::{render_dot, render_html, render_tree};

fn usage() {
    eprintln!("usage: fdf-rs [--ast|--dot|--html] <file.fdf>...");
    eprintln!("  (no flag)  check the files and print their problems");
    eprintln!("  --ast      print the statements as an indented tree");
    eprintln!("  --dot      print the statements as a Graphviz DOT graph");
    eprintln!("  --html     print a self-contained viewer page (source + tree)");
}

fn main() -> ExitCode {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let mode = match args.first().map(String::as_str) {
        Some("-h" | "--help") => {
            usage();
            return ExitCode::SUCCESS;
        }
        Some(m @ ("--ast" | "--dot" | "--html")) => {
            let m = m.to_string();
            args.remove(0);
            m
        }
        _ => String::new(),
    };
    if args.is_empty() || (!mode.is_empty() && args.len() != 1) {
        usage();
        return ExitCode::FAILURE;
    }
    let mut failed = false;
    for path in &args {
        let src = match fs::read(path) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(err) => {
                eprintln!("{path}: {err}");
                failed = true;
                continue;
            }
        };
        // Parsing never fails as a whole.
        let doc = fdf_rs::parse(&src);
        match mode.as_str() {
            "--ast" => print!("{}", render_tree(&doc)),
            "--dot" => print!("{}", render_dot(&doc)),
            "--html" => print!("{}", render_html(&doc, &src, path)),
            _ => {
                for err in &doc.errors {
                    println!("{path}:{}:{}: error: {}", err.line, err.col, err.message);
                }
                if doc.errors.is_empty() {
                    println!("{path}: {} statements, no issues found", doc.walk().len());
                }
                failed |= !doc.errors.is_empty();
            }
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
