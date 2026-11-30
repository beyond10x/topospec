//! Tests of the list of planning and prose paths a pull request may change without the build.
//!
//! `ci/prose-only.sh` reads changed paths on stdin and exits 0 only when every one matches a
//! pattern of `ci/prose-paths.txt`; the `check` workflow runs it first and, on a prose-only pull
//! request, skips every step that installs or runs the build and runs the files and plan checks.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

/// The exit code of `sh ci/prose-only.sh` with `paths` on stdin, one per line.
fn prose_only(paths: &[&str]) -> Option<i32> {
    let root = repo_root();
    let mut child = Command::new("sh")
        .arg(root.join("ci/prose-only.sh"))
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run sh ci/prose-only.sh");
    let mut input = String::new();
    for path in paths {
        input.push_str(path);
        input.push('\n');
    }
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write paths");
    let output = child.wait_with_output().expect("wait for ci/prose-only.sh");
    assert!(
        output.status.code().is_some_and(|c| c == 0 || c == 1),
        "ci/prose-only.sh {paths:?}: {:?}, stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    output.status.code()
}

#[test]
fn a_planning_and_prose_only_set_skips_the_build() {
    assert_eq!(
        prose_only(&[
            ".engineering/planning/stories/x.md",
            ".engineering/project.yaml",
            "AGENTS.md",
            "docs/design/no-test-reads-this.md",
        ]),
        Some(0)
    );
}

/// Story `prose-read-by-tests`: a pull request that changes only a Markdown file a test reads
/// runs the tests that read it; a planning file alone still skips them.
#[test]
fn a_markdown_file_a_test_reads_runs_the_build() {
    for path in [
        "docs/kpis.md",
        "docs/format.md",
        "docs/metaspec-pack.md",
        "docs/design/topospec-v0.1.md",
        "README.md",
    ] {
        assert_eq!(prose_only(&[path]), Some(1), "{path}");
        assert_eq!(
            prose_only(&["AGENTS.md", path]),
            Some(1),
            "AGENTS.md and {path}"
        );
    }
    assert_eq!(
        prose_only(&[".engineering/planning/story/load-speed.md"]),
        Some(0)
    );
}

/// The Rust sources whose string literals are searched for the files the tests read: every `.rs`
/// file under `crates/` except this module, whose Markdown literals are inputs of the classifier
/// and files of its fixture repositories, never files it reads.
fn rust_sources(root: &std::path::Path) -> Vec<(PathBuf, String)> {
    let this = root.join("crates/topospec-cli/tests/prose_paths.rs");
    let mut sources = Vec::new();
    let mut dirs = vec![root.join("crates")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("read a directory under crates/") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "target") {
                    dirs.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rs") && path != this {
                let text = std::fs::read_to_string(&path).expect("a Rust source reads");
                sources.push((path, text));
            }
        }
    }
    sources.sort();
    sources
}

/// The contents of the string literals of the Rust source `text` (plain, byte and raw strings),
/// without comments and character literals. Escapes are left as written.
fn string_literals(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut found = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b[i..].starts_with(b"/*") {
            let mut depth = 0;
            while i < b.len() {
                if b[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if b[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if b[i] == b'\'' {
            if b.get(i + 1) == Some(&b'\\') {
                i += 3;
                while i < b.len() && b[i] != b'\'' {
                    i += 1;
                }
                i += 1;
            } else {
                let width = text[i + 1..].chars().next().map_or(1, char::len_utf8);
                if b.get(i + 1 + width) == Some(&b'\'') {
                    i += 2 + width;
                } else {
                    i += 1;
                }
            }
        } else if b[i] == b'"' {
            let start = i + 1;
            i = start;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            found.push(&text[start..i.min(b.len())]);
            i += 1;
        } else if b[i] == b'r'
            && (i == 0 || !ident(b[i - 1]) || (b[i - 1] == b'b' && (i == 1 || !ident(b[i - 2]))))
            && {
                let hashes = b[i + 1..].iter().take_while(|&&c| c == b'#').count();
                b.get(i + 1 + hashes) == Some(&b'"')
            }
        {
            let hashes = b[i + 1..].iter().take_while(|&&c| c == b'#').count();
            let start = i + 2 + hashes;
            let mut close = String::from("\"");
            close.push_str(&"#".repeat(hashes));
            let end = text[start..].find(&close).map_or(b.len(), |at| start + at);
            found.push(&text[start..end]);
            i = end + close.len();
        } else {
            i += 1;
        }
    }
    found
}

/// The file `token` names relative to the directory `base` under `root`, as a path relative to
/// `root`: `.` and `..` resolved by name, and nothing when it leaves `root` or is not a file.
fn file_under(root: &std::path::Path, base: &std::path::Path, token: &str) -> Option<String> {
    let mut parts: Vec<String> = base
        .strip_prefix(root)
        .ok()?
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    for part in token.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part.to_string()),
        }
    }
    let rel = parts.join("/");
    (!rel.is_empty() && root.join(&rel).is_file()).then_some(rel)
}

/// The directories a literal of the Rust source `source` may name a file relative to, besides
/// the repository root (design § 22 R27 (5)): its crate directory `crates/<name>` (a join on
/// `CARGO_MANIFEST_DIR`) and its own directory (`include_str!`, `include_bytes!`). None for a
/// source outside `root`.
fn source_bases(root: &std::path::Path, source: &std::path::Path) -> Vec<PathBuf> {
    let Ok(rel) = source.strip_prefix(root) else {
        return Vec::new();
    };
    let mut bases = Vec::new();
    let mut components = rel.components();
    if let (Some(first), Some(name), Some(_)) =
        (components.next(), components.next(), components.next())
        && first.as_os_str() == "crates"
    {
        bases.push(root.join("crates").join(name.as_os_str()));
    }
    if let Some(dir) = source.parent() {
        bases.push(dir.to_path_buf());
    }
    bases
}

/// The files under `root` that the Rust `sources` name in a string literal: each run of path
/// characters of a literal that is a file relative to the repository root, without a leading
/// `/`, `./` or `../` (`"../../docs/format.md"` joined to a crate directory names
/// `docs/format.md`), or relative to the source's crate directory or its own directory
/// ([`source_bases`]).
fn files_named(root: &std::path::Path, sources: &[(PathBuf, String)]) -> Vec<String> {
    let mut files = std::collections::BTreeSet::new();
    for (source, text) in sources {
        let bases = source_bases(root, source);
        for literal in string_literals(text) {
            let path_char = |c: char| c.is_ascii_alphanumeric() || "._/-".contains(c);
            for token in literal.split(|c: char| !path_char(c)) {
                if !token.starts_with('/') {
                    for base in &bases {
                        if let Some(file) = file_under(root, base, token) {
                            files.insert(file);
                        }
                    }
                }
                let mut token = token;
                loop {
                    let stripped = token
                        .strip_prefix("../")
                        .or_else(|| token.strip_prefix("./"))
                        .or_else(|| token.strip_prefix('/'));
                    match stripped {
                        Some(rest) => token = rest,
                        None => break,
                    }
                }
                if !token.is_empty() && root.join(token).is_file() {
                    files.insert(token.to_string());
                }
            }
        }
    }
    files.into_iter().collect()
}

/// The exit code of `sh ci/prose-only.sh` under `root` with the one path `path` on stdin.
fn prose_only_in(root: &std::path::Path, path: &str) -> Option<i32> {
    let mut child = Command::new("sh")
        .arg(root.join("ci/prose-only.sh"))
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run sh ci/prose-only.sh");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(format!("{path}\n").as_bytes())
        .expect("write the path");
    let output = child.wait_with_output().expect("wait for ci/prose-only.sh");
    output.status.code()
}

/// The files the Rust `sources` name that `ci/prose-only.sh` under `root` calls prose: a pull
/// request that changes only one of them would skip the tests that read it.
fn prose_files_read(root: &std::path::Path, sources: &[(PathBuf, String)]) -> Vec<String> {
    files_named(root, sources)
        .into_iter()
        .filter(|file| prose_only_in(root, file) != Some(1))
        .collect()
}

/// Every file under `root` as a path relative to it, `/`-separated; directories named `.git`,
/// `target` or `node_modules` (the dependencies of the documentation site under `website/`) are
/// skipped.
fn tree_paths(root: &std::path::Path) -> Vec<String> {
    let mut paths = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("read a directory of the tree") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                if path
                    .file_name()
                    .is_some_and(|n| n != ".git" && n != "target" && n != "node_modules")
                {
                    dirs.push(path);
                }
            } else if let Ok(rel) = path.strip_prefix(root) {
                let parts: Vec<String> = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                paths.push(parts.join("/"));
            }
        }
    }
    paths.sort();
    paths
}

/// Whether the `case` pattern `pattern` matches one of `paths`, decided by `sh` with the
/// matching `ci/prose-only.sh` uses, so a `*` matches across `/`. The paths go to `sh` in chunks,
/// so that no tree is too large for the argument list of one process.
fn pattern_matches_a_path(pattern: &str, paths: &[String]) -> bool {
    paths
        .chunks(1000)
        .any(|chunk| pattern_matches_one_of(pattern, chunk))
}

/// Whether the `case` pattern `pattern` matches one of `paths`, in one run of `sh`.
fn pattern_matches_one_of(pattern: &str, paths: &[String]) -> bool {
    let status = Command::new("sh")
        .arg("-c")
        .arg("pattern=$1; shift; for path do case $path in $pattern) exit 0 ;; esac; done; exit 1")
        .arg("prose-pattern")
        .arg(pattern)
        .args(paths)
        .status()
        .expect("run sh");
    match status.code() {
        Some(0) => true,
        Some(1) => false,
        other => panic!("sh matching {pattern}: {other:?}"),
    }
}

/// The lines `!<line>` of the path list `list` that hold nothing under `root`, in list order: a
/// file path (no `*`, `?` or `[`) that no Rust source names (`named`), or a pattern that matches
/// no file of the tree (design § 22 R27 (6)).
fn stale_not_prose_lines(root: &std::path::Path, list: &str, named: &[String]) -> Vec<String> {
    let mut paths: Option<Vec<String>> = None;
    list.lines()
        .filter_map(|line| line.strip_prefix('!'))
        .filter(|line| {
            if line.contains(['*', '?', '[']) {
                let paths = paths.get_or_insert_with(|| tree_paths(root));
                !pattern_matches_a_path(line, paths)
            } else {
                !named.iter().any(|n| n == line)
            }
        })
        .map(str::to_string)
        .collect()
}

#[test]
fn no_file_a_test_reads_is_prose() {
    let root = repo_root();
    let sources = rust_sources(&root);
    assert!(
        sources.len() > 50,
        "the Rust sources under crates/ were not found: {}",
        sources.len()
    );
    let named = files_named(&root, &sources);
    for read in [
        "docs/kpis.md",
        "docs/format.md",
        "docs/metaspec-pack.md",
        "docs/design/topospec-v0.1.md",
        "README.md",
    ] {
        assert!(
            named.iter().any(|n| n == read),
            "the derivation misses {read}, which a test reads: {named:?}"
        );
    }
    assert_eq!(
        prose_files_read(&root, &sources),
        Vec::<String>::new(),
        "a pull request that changes only one of these files skips the tests that read it: add \
         a line `!<path>` to ci/prose-paths.txt"
    );
    let list =
        std::fs::read_to_string(root.join("ci/prose-paths.txt")).expect("read ci/prose-paths.txt");
    assert_eq!(
        stale_not_prose_lines(&root, &list, &named),
        Vec::<String>::new(),
        "lines `!<path>` of ci/prose-paths.txt that name no file a test reads, or `!<pattern>` \
         that match no path of the repository"
    );
}

/// Design § 22 R27 (6): a `!` line is a file path, which a test must name, or a pattern, which
/// must match at least one path of the tree.
#[test]
fn a_not_prose_line_is_a_named_file_or_a_pattern_that_matches_a_path() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("prose-stale-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for file in [
        "docs/read.md",
        "docs/unread.md",
        "fixtures/a/b/c.yaml",
        "crates/x/src/lib.rs",
    ] {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, "x\n").expect("write a planted file");
    }
    let list = concat!(
        ".engineering/*\n",
        "*.md\n",
        "!docs/read.md\n",
        "!docs/unread.md\n",
        "!docs/gone.md\n",
        "!fixtures/*\n",
        "!crates/*/src/*.rs\n",
        "!nothing/*\n",
        "!docs/[xy].md\n",
    );
    let stale = stale_not_prose_lines(&dir, list, &["docs/read.md".to_string()]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        stale,
        vec![
            "docs/unread.md",
            "docs/gone.md",
            "nothing/*",
            "docs/[xy].md"
        ],
        "a file line no test names and a pattern that matches no path are stale; a named file \
         and a pattern that matches a path at any depth are not"
    );
}

/// Design § 22 R27 (4): a Markdown file under a directory the tests read as a tree is never
/// prose, at any depth; the same name outside those trees still is.
#[test]
fn a_markdown_file_under_a_tree_the_tests_read_runs_the_build() {
    for path in [
        "fixtures/b10x/README.md",
        "fixtures/x/y/z/notes.md",
        "crates/x/README.md",
        "crates/x/tests/fixtures/a/notes.md",
        "spec/notes.md",
        "spec/1-x/y/notes.md",
    ] {
        assert_eq!(prose_only(&[path]), Some(1), "{path}");
        assert_eq!(
            prose_only(&[".engineering/project.yaml", path]),
            Some(1),
            "planning and {path}"
        );
    }
    for path in [
        "a/fixtures/x.md",
        "specs/x.md",
        "docs/crates/x.md",
        "docs/fixtures/x.md",
    ] {
        assert_eq!(prose_only(&[path]), Some(0), "{path}");
    }
}

#[test]
fn a_list_of_only_not_prose_lines_is_refused() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("prose-only-bang-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ci")).expect("ci/ of the fixture tree");
    std::fs::copy(
        repo_root().join("ci/prose-only.sh"),
        dir.join("ci/prose-only.sh"),
    )
    .expect("copy the classifier");
    std::fs::write(dir.join("ci/prose-paths.txt"), "!docs/kpis.md\n\n").expect("write the list");
    let code = prose_only_in(&dir, "docs/x.md");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, Some(2), "a list without a pattern decides nothing");
}

#[test]
fn the_derivation_finds_a_planted_test_that_reads_a_prose_file() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("prose-planted-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let real = repo_root();
    for file in ["ci/prose-only.sh", "ci/prose-paths.txt"] {
        std::fs::create_dir_all(dir.join("ci")).expect("ci/ of the planted tree");
        std::fs::copy(real.join(file), dir.join(file)).expect("copy the classifier");
    }
    for file in [
        "docs/planted.md",
        "docs/raw.md",
        "docs/design/up.md",
        "docs/commented.md",
        "docs/kpis.md",
        "crates/x/tests/data.yaml",
    ] {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, "x\n").expect("write a planted file");
    }
    let planted = concat!(
        "// \"docs/commented.md\" in a comment is not a read\n",
        "/* \"docs/commented.md\" /* nested */ \"docs/commented.md\" */\n",
        "#[test]\n",
        "fn reads<'a>() {\n",
        "    let quote = '\"';\n",
        "    let page = std::fs::read_to_string(repo().join(\"docs/planted.md\")).unwrap();\n",
        "    let raw = std::fs::read_to_string(repo().join(r#\"docs/raw.md\"#)).unwrap();\n",
        "    let up = Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"../../docs/design/up.md\");\n",
        "    let kpis = std::fs::read_to_string(repo().join(\"docs/kpis.md\")).unwrap();\n",
        "    let data = std::fs::read_to_string(\"crates/x/tests/data.yaml\").unwrap();\n",
        "}\n",
    );
    let sources = vec![(PathBuf::from("planted.rs"), planted.to_string())];
    let found = prose_files_read(&dir, &sources);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        found,
        vec!["docs/design/up.md", "docs/planted.md", "docs/raw.md"],
        "a planted test that reads a Markdown file the classifier calls prose is found; a file \
         of a `!` line (docs/kpis.md), a code file and a path in a comment are not"
    );
}

#[test]
fn a_set_with_one_code_path_runs_the_build() {
    assert_eq!(prose_only(&["README.md", "crates/x/src/lib.rs"]), Some(1));
    assert_eq!(
        prose_only(&[".engineering/project.yaml", ".github/workflows/check.yml"]),
        Some(1)
    );
}

#[test]
fn an_empty_set_runs_the_build() {
    assert_eq!(prose_only(&[]), Some(1));
}

#[test]
fn a_path_that_only_contains_md_runs_the_build() {
    for path in [
        "docs/x.md.rs",
        "x.mdx",
        "engineering/x.rs",
        "a/.engineering/x.rs",
    ] {
        assert_eq!(prose_only(&[path]), Some(1), "{path}");
    }
}

/// The steps of the job in a workflow `text` whose job's steps sit under `    steps:`, each as
/// its lines of text.
pub(crate) fn steps_of(text: &str) -> Vec<String> {
    let steps = text
        .split_once("\n    steps:\n")
        .expect("steps: of the check job")
        .1;
    let mut blocks: Vec<String> = Vec::new();
    for line in steps.lines() {
        if line.starts_with("      - ") {
            blocks.push(String::new());
        } else if !line.is_empty() && !line.starts_with("       ") {
            break;
        }
        if let Some(block) = blocks.last_mut() {
            block.push_str(line);
            block.push('\n');
        }
    }
    blocks
}

/// The skip condition every step that builds or tests carries.
const SKIP: &str = "if: steps.paths.outputs.prose_only != 'true'";

/// Whether `step` carries [`SKIP`]: an `if:` that is the condition itself, or the condition
/// joined to others with `&&` only. Any `||` could run the step on a prose-only pull request.
pub(crate) fn carries_skip(step: &str) -> bool {
    let condition = SKIP.strip_prefix("if:").expect("SKIP is an if:").trim();
    step.lines().any(|line| {
        line.trim_start().strip_prefix("if:").is_some_and(|expr| {
            !expr.contains("||") && expr.split("&&").any(|part| part.trim() == condition)
        })
    })
}

/// The steps among `steps` that do not carry [`SKIP`].
fn unskipped(steps: &[String]) -> Vec<&String> {
    steps.iter().filter(|s| !carries_skip(s)).collect()
}

/// What in a step's text says it installs or runs the Rust build: a step that names one of these
/// must carry [`SKIP`], and a skipped job's log must not show one.
const BUILD_WORDS: [&str; 6] = [
    "cargo",
    "rustup",
    "rustc",
    "rust-cache",
    "nextest",
    "task check",
];

/// The words of [`BUILD_WORDS`] that `text` names, in any case.
pub(crate) fn build_words(text: &str) -> Vec<&'static str> {
    let text = text.to_lowercase();
    BUILD_WORDS
        .into_iter()
        .filter(|w| text.contains(w))
        .collect()
}

#[test]
fn the_step_parser_finds_a_step_without_the_skip_condition() {
    let text = format!(
        "jobs:\n  check:\n    steps:\n      - uses: a\n\n      - name: b\n        {SKIP} && x\n        run: |\n          b\n      - name: c\n        if: steps.other.outputs.y != 'true'\n        run: c\n      - name: d\n        if: x && !({SKIP_CONDITION} && y)\n  other:\n    steps:\n      - run: d\n",
        SKIP_CONDITION = SKIP.strip_prefix("if: ").expect("if:")
    );
    let steps = steps_of(&text);
    assert_eq!(steps.len(), 4, "{steps:?}");
    assert_eq!(unskipped(&steps[1..]), vec![&steps[2], &steps[3]]);
}

#[test]
fn a_build_word_is_found_in_any_case() {
    assert_eq!(
        build_words("env:\n  CARGO_TERM_COLOR: always\n"),
        vec!["cargo"]
    );
    assert_eq!(
        build_words("run: rustup toolchain install x; rustc --version"),
        vec!["rustup", "rustc"]
    );
    assert_eq!(build_words("run: task files plan"), Vec::<&str>::new());
}

#[test]
fn the_check_job_runs_prose_only_first_and_skips_every_build_step() {
    let text = std::fs::read_to_string(repo_root().join(".github/workflows/check.yml"))
        .expect("read .github/workflows/check.yml");
    let steps = steps_of(&text);
    let before_steps = text.split_once("\n    steps:\n").expect("steps:").0;
    assert_eq!(
        build_words(before_steps),
        Vec::<&str>::new(),
        "a workflow or job setting names the build; a skipped job's log shows it"
    );
    assert!(
        steps[0].contains("uses: actions/checkout@") && steps[0].contains("fetch-depth: 2"),
        "the first step must check out the merge commit with its parents: {}",
        steps[0]
    );
    let paths = &steps[1];
    assert!(
        paths.contains("id: paths") && paths.contains("sh ci/prose-only.sh"),
        "the second step must be the path check: {paths}"
    );
    let later = &steps[2..];
    assert!(
        later
            .iter()
            .any(|s| s.contains("run: task check") && carries_skip(s)),
        "the gate step is not after the path check or does not carry `{SKIP}`"
    );
    assert!(
        later
            .iter()
            .any(|s| s.contains("run: task files plan") && !carries_skip(s)),
        "no step runs the files and plan checks on a prose-only pull request"
    );
    let unskipped_builds: Vec<(&String, Vec<&str>)> = steps[..2]
        .iter()
        .chain(unskipped(later))
        .map(|s| (s, build_words(s)))
        .filter(|(_, words)| !words.is_empty())
        .collect();
    assert!(
        unskipped_builds.is_empty(),
        "steps a prose-only pull request runs that name the build (carry `{SKIP}`): \
         {unskipped_builds:?}"
    );
}

/// The `run: |` body of the path check step (the second step of the `check` job).
fn paths_step_script() -> String {
    let text = std::fs::read_to_string(repo_root().join(".github/workflows/check.yml"))
        .expect("read .github/workflows/check.yml");
    let steps = steps_of(&text);
    let step = &steps[1];
    let body = step
        .split_once("        run: |\n")
        .expect("run: | of the path check step")
        .1;
    let mut script = String::new();
    for line in body.lines() {
        script.push_str(line.strip_prefix("          ").unwrap_or(line.trim_start()));
        script.push('\n');
    }
    script
}

/// Runs `git` in `dir` with no user or system configuration.
fn git(dir: &std::path::Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// The `prose_only` output the path check step `script` writes for a pull request whose head
/// applies `edits` (a path and its new content, `None` to delete it) to a small base tree, run
/// on the merge commit as `actions/checkout` leaves it.
fn paths_step_output(name: &str, script: &str, edits: &[(&str, Option<&str>)]) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("prose-step-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("fixture dir");
    let root = repo_root();
    let base: [(&str, String); 6] = [
        (
            "ci/prose-only.sh",
            std::fs::read_to_string(root.join("ci/prose-only.sh")).expect("prose-only.sh"),
        ),
        (
            "ci/prose-paths.txt",
            std::fs::read_to_string(root.join("ci/prose-paths.txt")).expect("prose-paths.txt"),
        ),
        ("README.md", "readme\n".to_string()),
        ("CLAUDE.md", "Read AGENTS.md.\n".to_string()),
        ("crates/x/src/lib.rs", "pub fn x() {}\n".to_string()),
        (".engineering/project.yaml", "name: x\n".to_string()),
    ];
    let write = |path: &str, content: Option<&str>| {
        let file = repo.join(path);
        match content {
            Some(content) => {
                std::fs::create_dir_all(file.parent().expect("parent")).expect("mkdir");
                std::fs::write(&file, content).expect("write fixture file");
            }
            None => std::fs::remove_file(&file).expect("delete fixture file"),
        }
    };
    git(&repo, &["init", "-q", "-b", "base"]);
    for (path, content) in &base {
        write(path, Some(content));
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    git(&repo, &["switch", "-q", "-c", "pr"]);
    for (path, content) in edits {
        write(path, *content);
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "pr"]);
    let head = git(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["switch", "-q", "base"]);
    git(
        &repo,
        &["commit", "-q", "--allow-empty", "-m", "base moves"],
    );
    git(&repo, &["merge", "-q", "--no-ff", "-m", "merge", "pr"]);
    let script_file = dir.join("step.sh");
    std::fs::write(&script_file, script).expect("write step script");
    let output_file = dir.join("github-output");
    let run = Command::new("bash")
        .args(["--noprofile", "--norc", "-eo", "pipefail"])
        .arg(&script_file)
        .current_dir(&repo)
        .env("EVENT", "pull_request")
        .env("PR_HEAD", &head)
        .env("GITHUB_OUTPUT", &output_file)
        .env("RUNNER_TEMP", &dir)
        .output()
        .expect("run the path check step");
    assert!(
        run.status.success(),
        "path check step: {:?}\n{}\n{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let outputs = std::fs::read_to_string(&output_file).expect("read GITHUB_OUTPUT");
    let value = outputs
        .lines()
        .find_map(|l| l.strip_prefix("prose_only="))
        .expect("prose_only output")
        .to_string();
    let _ = std::fs::remove_dir_all(&dir);
    value
}

#[test]
fn the_path_check_step_skips_a_planning_pull_request_and_runs_a_code_one() {
    let script = paths_step_script();
    assert_eq!(
        paths_step_output(
            "planning",
            &script,
            &[(".engineering/planning/stories/y.md", Some("y\n"))]
        ),
        "true"
    );
    assert_eq!(
        paths_step_output(
            "code",
            &script,
            &[("README.md", Some("new\n")), ("crates/x/src/lib.rs", None)]
        ),
        "false"
    );
}

#[test]
fn a_pull_request_that_breaks_the_files_check_does_not_pass_without_it() {
    let taskfile = std::fs::read_to_string(repo_root().join("Taskfile.yml")).expect("Taskfile");
    assert!(
        taskfile.contains("grep -q 'AGENTS.md' CLAUDE.md"),
        "the files check of the gate no longer reads CLAUDE.md; this case is stale"
    );
    let skipped = paths_step_output(
        "files-check",
        &paths_step_script(),
        &[("CLAUDE.md", Some("no pointer\n"))],
    ) == "true";
    let text = std::fs::read_to_string(repo_root().join(".github/workflows/check.yml"))
        .expect("read .github/workflows/check.yml");
    let steps = steps_of(&text);
    let runs_files_check = steps[2..].iter().any(|s| {
        !unskipped(std::slice::from_ref(s)).is_empty()
            && (s.contains("task files") || s.contains("grep -q 'AGENTS.md' CLAUDE.md"))
    });
    assert!(
        !skipped || runs_files_check,
        "a pull request that only drops the AGENTS.md pointer from CLAUDE.md skips every later \
         step, and no step run on a prose-only pull request runs the files check that fails on it"
    );
}

#[test]
fn the_skip_condition_check_refuses_a_condition_that_widens_it() {
    let text = format!(
        "jobs:\n  check:\n    steps:\n      - uses: a\n      - name: b\n        {SKIP} || always()\n        run: cargo build\n      - name: c\n        {SKIP} || github.event_name == 'pull_request'\n        run: cargo test\n"
    );
    let steps = steps_of(&text);
    assert_eq!(steps.len(), 3, "{steps:?}");
    assert_eq!(
        unskipped(&steps[1..]),
        vec![&steps[1], &steps[2]],
        "a step whose condition is the skip condition `||` something else runs on a prose-only \
         pull request"
    );
}

/// Adversary, story `prose-read-by-tests`: design § 22 R27 (3) lets a test name the file it
/// reads "in one literal, relative to the repository root or to its crate directory". A literal
/// relative to the crate directory without `../` (`tests/fixtures/notes.md` joined to
/// `CARGO_MANIFEST_DIR`, or `include_str!` of a path beside the test source) is never looked up
/// under the crate, so a Markdown file read that way is not found and stays prose.
#[test]
fn the_derivation_finds_a_markdown_file_named_relative_to_its_crate() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("prose-crate-relative-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let real = repo_root();
    std::fs::create_dir_all(dir.join("ci")).expect("ci/ of the planted tree");
    std::fs::copy(real.join("ci/prose-only.sh"), dir.join("ci/prose-only.sh"))
        .expect("copy the classifier");
    // The real list holds `!crates/*` (R27 (4)), which keeps every file under crates/ out of the
    // skip whether or not the derivation finds it; this list leaves the derivation to decide.
    std::fs::write(dir.join("ci/prose-paths.txt"), ".engineering/*\n*.md\n")
        .expect("write the list");
    for file in [
        "crates/x/tests/fixtures/notes.md",
        "crates/x/tests/fixtures/table.md",
    ] {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, "x\n").expect("write a planted file");
    }
    let planted = concat!(
        "#[test]\n",
        "fn reads() {\n",
        "    let notes = Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"tests/fixtures/notes.md\");\n",
        "    let table = include_str!(\"fixtures/table.md\");\n",
        "}\n",
    );
    let sources = vec![(dir.join("crates/x/tests/reads.rs"), planted.to_string())];
    let found = prose_files_read(&dir, &sources);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        found,
        vec![
            "crates/x/tests/fixtures/notes.md",
            "crates/x/tests/fixtures/table.md"
        ],
        "a Markdown file a test reads by a path relative to its crate is prose to the classifier \
         and the derivation does not find it"
    );
}
