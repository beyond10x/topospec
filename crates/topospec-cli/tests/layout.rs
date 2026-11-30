//! The crate's tests all run: the crate builds one test binary (`tests/main.rs`) and turns off
//! auto-discovered test targets, unit tests and doctests (`Cargo.toml`). So every `tests/*.rs`
//! file must be a module of `tests/main.rs`, and no file under `src/` may hold a test or a
//! doctest. Both would be skipped without a word.

use std::path::{Path, PathBuf};

/// The stems of `files` (names of `tests/*.rs`) that `main_rs` does not declare as `mod <stem>;`.
fn undeclared(files: &[&str], main_rs: &str) -> Vec<String> {
    let declared: Vec<String> = main_rs
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
        .filter_map(|line| line.strip_prefix("mod "))
        .filter_map(|rest| rest.split(';').next())
        .map(|name| name.trim().to_string())
        .collect();
    files
        .iter()
        .filter(|stem| **stem != "main" && !declared.iter().any(|d| d == *stem))
        .map(|stem| stem.to_string())
        .collect()
}

/// What in a source file under `src/` would be a test that never runs: a `#[test]` attribute,
/// a `cfg` naming `test`, or a code fence in a doc comment that is not marked `text` or `ignore`.
fn unrun_tests(text: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    let flat: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if flat.contains("#[test]") {
        found.push("#[test]");
    }
    let mut rest = flat.as_str();
    let mut cfg_test = false;
    while let Some(at) = rest.find("cfg(") {
        rest = &rest[at + "cfg(".len()..];
        let mut depth = 1;
        let end = rest
            .char_indices()
            .find_map(|(i, c)| {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                (depth == 0).then_some(i)
            })
            .unwrap_or(rest.len());
        cfg_test |= rest[..end]
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|token| token == "test");
    }
    if cfg_test {
        found.push("cfg(test)");
    }
    let mut in_fence = false;
    let mut doctest = false;
    for line in text.lines() {
        let line = line.trim_start();
        let Some(doc) = line
            .strip_prefix("///")
            .or_else(|| line.strip_prefix("//!"))
        else {
            continue;
        };
        let Some(info) = doc.trim().strip_prefix("```") else {
            continue;
        };
        if in_fence {
            in_fence = false;
            continue;
        }
        in_fence = true;
        let info = info.trim();
        if !(info.starts_with("text") || info.starts_with("ignore")) {
            doctest = true;
        }
    }
    if doctest {
        found.push("doctest");
    }
    found
}

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rs_files(dir: &Path, recurse: bool) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("read dir") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                if recurse {
                    dirs.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

#[test]
fn an_undeclared_test_file_is_found() {
    let main_rs = "//! doc\n\nmod alpha;\nmod  gamma ;\n// mod beta;\n";
    assert_eq!(
        undeclared(&["main", "alpha", "beta", "gamma"], main_rs),
        vec!["beta".to_string()]
    );
}

#[test]
fn a_test_in_src_is_found() {
    for (text, found) in [
        ("#[test]\nfn f() {}", vec!["#[test]"]),
        ("# [ test ]\nfn f() {}", vec!["#[test]"]),
        ("#[cfg(test)]\nmod tests {}", vec!["cfg(test)"]),
        ("#[cfg(all(test, unix))]\nmod tests {}", vec!["cfg(test)"]),
        (
            "/// ```\n/// assert!(true);\n/// ```\nfn f() {}",
            vec!["doctest"],
        ),
        ("//! ```rust\n//! assert!(true);\n//! ```", vec!["doctest"]),
        ("/// ```text\n/// a b\n/// ```\nfn f() {}", vec![]),
        ("/// ```ignore\n/// a b\n/// ```\nfn f() {}", vec![]),
        ("#[cfg(unix)]\nfn testing() {}\nlet test = 1;", vec![]),
    ] {
        assert_eq!(unrun_tests(text), found, "in {text:?}");
    }
}

#[test]
fn every_test_file_is_a_module_of_main() {
    let tests = crate_dir().join("tests");
    let main_rs = std::fs::read_to_string(tests.join("main.rs")).expect("read tests/main.rs");
    let stems: Vec<String> = rs_files(&tests, false)
        .iter()
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
        .collect();
    let stems: Vec<&str> = stems.iter().map(String::as_str).collect();
    assert!(stems.contains(&"layout"), "tests/ was not read: {stems:?}");
    assert_eq!(
        undeclared(&stems, &main_rs),
        Vec::<String>::new(),
        "tests/*.rs files tests/main.rs does not declare: they never run"
    );
}

#[test]
fn no_file_under_src_holds_a_test() {
    let files = rs_files(&crate_dir().join("src"), true);
    assert!(!files.is_empty(), "no source file under src/");
    let offending: Vec<String> = files
        .iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(path).expect("read source");
            let found = unrun_tests(&text);
            (!found.is_empty()).then(|| format!("{}: {}", path.display(), found.join(", ")))
        })
        .collect();
    assert!(
        offending.is_empty(),
        "tests under src/ never run; move them to tests/: {offending:?}"
    );
}
