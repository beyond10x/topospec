//! The getting-started page of the documentation site (`website/getting-started.md`) shows
//! transcripts that are committed files under `website/getting-started/`, one per command, which
//! the site includes as they are. Each transcript is the command line, its output and its exit
//! status as a shell session prints them:
//!
//! ```text
//! $ topospec <arguments>
//! <stdout, then stderr>
//! $ echo $?
//! <exit status>
//! ```
//!
//! The test here runs the command of each transcript from the repository root and compares the
//! whole transcript with what it printed, so the page cannot drift from the command. The command
//! line must be words of a fixed safe set of characters separated by single spaces, so the test
//! runs what a shell runs from the page; and the `file=` blocks of the page must be these
//! transcripts, each once, so the page shows nothing the test does not hold.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

/// The directory of the transcripts, relative to the repository root.
const TRANSCRIPTS: &str = "website/getting-started";

/// The subcommands the page walks the b10x fixture through, in its order.
const WALK: [&str; 3] = ["validate", "graph", "check"];

/// The transcripts under `root`: file name and text, sorted by name.
fn transcripts(root: &Path) -> Vec<(String, String)> {
    let dir = root.join(TRANSCRIPTS);
    let mut found: Vec<(String, String)> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .map(|path| {
            let name = path
                .file_name()
                .expect("a file name")
                .to_string_lossy()
                .into_owned();
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
            (name, text)
        })
        .collect();
    found.sort();
    found
}

/// A character of a word of a command line. A word of these characters means nothing else to a
/// shell: no quote, escape, comment, glob, expansion, operator, grouping or white space other than
/// the single space between words.
fn is_word_character(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | '=' | ':' | ',' | '+')
}

/// The arguments of the transcript `text`, named `name`. Its first line is the command line, in
/// the one grammar a shell passes word for word: `$ topospec`, then one or more words, each
/// preceded by a single space and made of `is_word_character` only. Any other line is refused
/// with the file and line.
fn arguments<'a>(name: &str, text: &'a str) -> Vec<&'a str> {
    let first = text.split('\n').next().unwrap_or_default();
    let words: Option<Vec<&str>> = first.strip_prefix("$ topospec ").and_then(|rest| {
        let words: Vec<&str> = rest.split(' ').collect();
        words
            .iter()
            .all(|word| !word.is_empty() && word.chars().all(is_word_character))
            .then_some(words)
    });
    words.unwrap_or_else(|| {
        panic!(
            "{TRANSCRIPTS}/{name}:1: the command line is not `$ topospec` and words of \
             [A-Za-z0-9-_./=:,+] separated by single spaces: {first:?}"
        )
    })
}

/// The `file=<path>` targets of the code blocks of the page `page`, sorted: every word of the page
/// that starts with `file=`, the form `website/src/remark-include-file.ts` fills a block from.
fn included(page: &str) -> Vec<&str> {
    let mut found: Vec<&str> = page
        .split_whitespace()
        .filter_map(|word| word.strip_prefix("file="))
        .collect();
    found.sort_unstable();
    found
}

/// The page that shows the transcripts, relative to the repository root.
const PAGE: &str = "website/getting-started.md";

#[test]
fn the_getting_started_page_includes_each_transcript_once_and_nothing_else() {
    let root = repo_root();
    let page =
        std::fs::read_to_string(root.join(PAGE)).unwrap_or_else(|e| panic!("read {PAGE}: {e}"));
    let expected: Vec<String> = transcripts(&root)
        .into_iter()
        .map(|(name, _)| format!("getting-started/{name}"))
        .collect();
    assert_eq!(
        included(&page),
        expected,
        "the `file=` blocks of {PAGE} are not the transcripts under {TRANSCRIPTS}, each once"
    );
}

/// The transcript of running `topospec` with `args` in `root`, in the form of the committed files.
fn run(root: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .current_dir(root)
        .output()
        .expect("run topospec");
    let code = output
        .status
        .code()
        .unwrap_or_else(|| panic!("topospec {args:?} ended without an exit status"));
    format!(
        "$ topospec {}\n{}{}$ echo $?\n{code}\n",
        args.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    )
}

#[test]
fn the_getting_started_transcripts_are_what_the_commands_print() {
    let root = repo_root();
    let found = transcripts(&root);
    let walked: Vec<&str> = found
        .iter()
        .map(|(name, text)| arguments(name, text)[0])
        .collect();
    for subcommand in WALK {
        assert!(
            walked.contains(&subcommand),
            "no transcript under {TRANSCRIPTS} runs `topospec {subcommand}`: {walked:?}"
        );
    }
    for (name, text) in &found {
        let args = arguments(name, text);
        assert!(
            args.contains(&"fixtures/b10x/ecosystem.yaml"),
            "{name}: the command does not read the b10x fixture: {args:?}"
        );
        let printed = run(&root, &args);
        assert_eq!(
            *text, printed,
            "{TRANSCRIPTS}/{name} is not what its command prints; write the right-hand side into it"
        );
    }
}

/// Adversarial case of story `docs-site`: the first line of a transcript is the command the page
/// shows, and `arguments` passes its words to `topospec` "as a shell passes them". A shell drops a
/// `#` comment and an empty word, splits at a tab and refuses a `(`; the test would run another
/// command than the page shows, so each of these lines must be refused like a quote or a `$` is.
#[test]
fn a_command_line_a_shell_reads_differently_is_refused() {
    let lines = [
        "$ topospec validate --spec fixtures/b10x/ecosystem.yaml # the example",
        "$ topospec validate  --spec fixtures/b10x/ecosystem.yaml",
        "$ topospec validate --spec fixtures/b10x/ecosystem.yaml ",
        "$ topospec validate\t--spec fixtures/b10x/ecosystem.yaml",
        "$ topospec validate --spec fixtures/b10x/ecosystem.yaml (strict)",
    ];
    let accepted: Vec<(&str, Vec<String>)> = lines
        .iter()
        .filter_map(|line| {
            let text = format!("{line}\n");
            std::panic::catch_unwind(|| {
                arguments("planted.txt", &text)
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .ok()
            .map(|args| (*line, args))
        })
        .collect();
    assert_eq!(
        accepted,
        Vec::<(&str, Vec<String>)>::new(),
        "command lines a shell runs as another command were accepted, with these arguments"
    );
}
