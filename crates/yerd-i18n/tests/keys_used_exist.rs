//! Every literal message id passed to `tr!(lang, "...")`, `t!("...")` or the
//! CLI's English-only `en!("...")` in the daemon, the CLI, the doctor and the
//! desktop bridge exists in the English catalog. Uses a small hand-written
//! scanner over the sources rather than a regex dependency.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::path::{Path, PathBuf};

use yerd_i18n::{has_message, Language};

const SCANNED: [&str; 4] = [
    "../../bin/yerd/src",
    "../../bin/yerdd/src",
    "../yerd-doctor/src",
    "../../apps/yerd-gui/src-tauri/src",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The string literal starting at `rest` (which must open with `"`).
fn literal(rest: &str) -> Option<&str> {
    let body = rest.strip_prefix('"')?;
    body.find('"').map(|end| &body[..end])
}

/// The literal id after a `tr!(` macro's first argument, skipping that
/// argument at bracket depth zero.
fn tr_key(args: &str) -> Option<&str> {
    let mut depth = 0_i32;
    for (i, c) in args.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => return None,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => return literal(args[i + 1..].trim_start()),
            '"' => return None,
            _ => {}
        }
    }
    None
}

/// Every literal id used in `source`, ignoring `//` comment lines. Works on
/// the whole text so calls that rustfmt wraps over several lines are found.
fn keys_in_source(source: &str) -> Vec<String> {
    let code: String = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let code = code.as_str();
    let mut keys = Vec::new();
    for (macro_name, takes_lang) in [("tr!(", true), ("t!(", false), ("en!(", false)] {
        let mut from = 0;
        while let Some(at) = code[from..].find(macro_name) {
            let start = from + at;
            from = start + macro_name.len();
            if code[..start].chars().next_back().is_some_and(is_ident) {
                continue;
            }
            let args = &code[from..];
            let key = if takes_lang {
                tr_key(args)
            } else {
                literal(args.trim_start())
            };
            if let Some(key) = key {
                keys.push(key.to_owned());
            }
        }
    }
    keys
}

#[test]
fn scanner_finds_literal_ids_only() {
    assert_eq!(
        keys_in_source(r#"let s = yerd_i18n::tr!(state.lang(), "daemon-x", name = n);"#),
        vec!["daemon-x"]
    );
    assert_eq!(
        keys_in_source(r#"tr!(f(a, b), "desktop-y") + &crate::t!("cli-z")"#),
        vec!["desktop-y", "cli-z"]
    );
    assert!(keys_in_source(r#"print!("not a key"); assert!("x"); eprint!("y")"#).is_empty());
    assert!(keys_in_source(r#"/// `t!("cli-...")` in a doc"#).is_empty());
    assert_eq!(
        keys_in_source("tr!(\n    lang,\n    \"desktop-w\",\n    n = 1,\n)"),
        vec!["desktop-w"]
    );
    assert!(keys_in_source("yerd_i18n::tr!($crate::i18n::lang(), $id $(, $k = $v)*)").is_empty());
}

#[test]
fn every_used_id_exists_in_english() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in SCANNED {
        rust_files(&root.join(dir), &mut files);
    }
    assert!(files.len() > 50, "scanned too few files: {}", files.len());
    let mut used = 0;
    let mut missing = Vec::new();
    for file in files {
        let source = std::fs::read_to_string(&file).unwrap();
        for key in keys_in_source(&source) {
            used += 1;
            if !has_message(Language::En, &key) {
                missing.push(format!("{}: {key}", file.display()));
            }
        }
    }
    assert!(missing.is_empty(), "ids missing from en: {missing:#?}");
    assert!(used > 0, "found no translated ids at all");
}
