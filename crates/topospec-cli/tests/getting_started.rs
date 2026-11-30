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
//! whole transcript with what it printed, so the page cannot drift from the command.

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

/// The arguments of the transcript `text`: its first line, `$ topospec ` and words separated by
/// single spaces, which a shell passes as they are written.
fn arguments<'a>(name: &str, text: &'a str) -> Vec<&'a str> {
    let first = text.lines().next().unwrap_or_default();
    let rest = first.strip_prefix("$ topospec ").unwrap_or_else(|| {
        panic!("{name}: the first line is not `$ topospec <arguments>`: {first:?}")
    });
    assert!(
        !rest.contains([
            '\'', '"', '\\', '*', '?', '[', '$', '~', '`', '|', '&', ';', '<', '>'
        ]),
        "{name}: the command line holds a character a shell would interpret: {first:?}"
    );
    rest.split(' ').collect()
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
