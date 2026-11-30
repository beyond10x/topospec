//! The ESS mutation audit of `spec/`, made once per change of its sources (story `audit-once`,
//! design § 22 R29). `ess verify conform mutate` runs in the `slow` lane alone: the ignored test
//! [`REGENERATE`] runs it and compares its result, byte for byte, with the committed file
//! [`RESULT`], which holds the report and the digest of its sources (every file of `spec/` and
//! the `ess` release `spec/ess-inputs.yaml` requires). The test step reads that file: it fails
//! when the digest is not the digest of `spec/` now (a stale result), and the audit's own
//! assertions read the committed report.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::load_speed::{expanded, task_parts, taskfile};

/// The committed result, relative to this crate.
pub(crate) const RESULT: &str = "tests/fixtures/mutation-audit.json";
/// The format of the committed result.
const FORMAT: &str = "topospec-mutation-audit/1";
/// The ignored test of the `slow` lane that runs the audit and compares it with [`RESULT`].
const REGENERATE: &str = "the_committed_mutation_audit_is_a_regeneration_of_spec";
/// The `ess` subcommand of the audit, spelled in two parts so that the source check below finds
/// the word only where the audit runs.
const AUDIT_WORD: &str = concat!("mu", "tate");

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn spec_dir() -> PathBuf {
    crate_dir().join("../../spec")
}

fn result_path() -> PathBuf {
    crate_dir().join(RESULT)
}

/// The `ess` release the `requires:` line of `ess-inputs.yaml` in `spec` names.
pub(crate) fn pinned_ess(spec: &Path) -> String {
    let inputs = std::fs::read_to_string(spec.join("ess-inputs.yaml")).expect("ess-inputs.yaml");
    inputs
        .lines()
        .find_map(|line| line.strip_prefix("requires:"))
        .and_then(|rest| rest.trim().strip_prefix("ess "))
        .map(|version| version.trim().to_string())
        .expect("ess-inputs.yaml requires an ess release: `requires: ess <version>`")
}

/// Every regular file under `dir`, as a path relative to `root` with `/` between its parts.
fn files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{} reads: {e}", dir.display())) {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            files(root, &path, out);
        } else {
            let relative = path
                .strip_prefix(root)
                .expect("under the root")
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            out.push((relative, path));
        }
    }
}

/// The digest of the audit's sources: SHA-256 over `ess <pin>\n`, then over each file of `spec`
/// in byte order of its relative path, `<path>\n<length>\n<bytes>`.
pub(crate) fn sources_digest(spec: &Path) -> String {
    let mut found = Vec::new();
    files(spec, spec, &mut found);
    found.sort();
    let mut hasher = Sha256::new();
    hasher.update(format!("ess {}\n", pinned_ess(spec)));
    for (relative, path) in found {
        let bytes = std::fs::read(&path).expect("a spec file reads");
        hasher.update(format!("{relative}\n{}\n", bytes.len()));
        hasher.update(&bytes);
    }
    let mut hex = String::from("sha256:");
    for byte in hasher.finalize() {
        write!(hex, "{byte:02x}").expect("a string takes the digest");
    }
    hex
}

/// The committed result, parsed.
pub(crate) fn committed() -> Value {
    let path = result_path();
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{} reads ({e}): `task slow` writes the mutation audit",
            path.display()
        )
    });
    serde_json::from_str(&text).expect("the committed mutation audit is JSON")
}

/// The committed `ess` report.
pub(crate) fn committed_report() -> Value {
    committed()["report"].clone()
}

/// What the audit finds wrong with one `ess` mutation report: a surviving mutant, a `sets:`
/// entry no view observes (`unobserved_field`), or a report without mutants or scenarios. Empty
/// when the audit passes.
pub(crate) fn findings(report: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let counts = &report["counts"];
    if counts["survived"] != 0 {
        found.push(format!("a mutant survived: {counts}"));
    }
    let survivors: Vec<&str> = report["mutants"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["verdict"] == "survived")
        .map(|m| m["id"].as_str().unwrap_or("?"))
        .collect();
    if !survivors.is_empty() {
        found.push(format!("surviving mutants: {survivors:?}"));
    }
    if counts["mutants"].as_u64().unwrap_or(0) == 0
        || report["baseline"]["scenarios"].as_u64().unwrap_or(0) == 0
    {
        found.push(format!(
            "the report holds no mutant or no scenario: {counts}, baseline {}",
            report["baseline"]
        ));
    }
    match report["unmutated_sites"].as_array() {
        None => found.push("the report lists no unmutated sites".to_string()),
        Some(sites) => {
            let unobserved: Vec<&str> = sites
                .iter()
                .filter(|s| s["reason"] == "unobserved_field")
                .map(|s| s["id"].as_str().unwrap_or("?"))
                .collect();
            if !unobserved.is_empty() {
                found.push(format!(
                    "sets no view observes, so no scenario pins them: {unobserved:?}"
                ));
            }
        }
    }
    found
}

/// Runs the audit in `spec/`, so that its `requires:` pin decides the release, and returns the
/// bytes of the result file it makes. Only the ignored test [`REGENERATE`] calls it.
fn regenerate() -> String {
    let spec = spec_dir();
    let pin = pinned_ess(&spec);
    let version = Command::new("ess")
        .current_dir(&spec)
        .arg("--version")
        .output()
        .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)");
    // A dispatcher that delegates to the pinned release may print its own version first; the
    // last line is the release that runs.
    let version = String::from_utf8_lossy(&version.stdout);
    assert_eq!(
        version.lines().last().map(str::trim),
        Some(format!("ess {pin}").as_str()),
        "the ess run in spec/ is the pinned release: {version}"
    );
    let args = [
        "verify",
        "conform",
        "mutate",
        "--path",
        ".",
        "--target",
        "interpreted",
        "--scenarios",
        "scenarios",
        "--strict-requires",
        "--format",
        "json",
    ];
    let output = Command::new("ess")
        .current_dir(&spec)
        .args(args)
        .output()
        .expect("the `ess` CLI runs");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "ess {args:?} printed no JSON ({e}), exit {:?}:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    let result = json!({
        "format": FORMAT,
        "sources_digest": sources_digest(&spec),
        "ess": pin,
        "command": format!("ess {}", args.join(" ")),
        "report": report,
    });
    let mut text = serde_json::to_string_pretty(&result).expect("the result serializes");
    text.push('\n');
    text
}

/// The `slow` lane: the audit, run now, makes the committed file byte for byte. When it does
/// not, the file is rewritten with the new result, so that the test step reads it, and the step
/// fails until the change is committed.
#[test]
#[ignore = "the mutation audit runs in `task slow`, not in the test step (design § 22 R29)"]
fn the_committed_mutation_audit_is_a_regeneration_of_spec() {
    let fresh = regenerate();
    let path = result_path();
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    if old != fresh {
        std::fs::write(&path, &fresh).expect("the result is written");
        panic!(
            "crates/topospec-core/{RESULT} was not the result of the mutation audit of spec/ now; it is rewritten: review and commit it"
        );
    }
}

/// The committed result is the audit of `spec/` as it is: its digest is the digest of every
/// file of `spec/` and of the pinned `ess`. A change of `spec/` without `task slow` fails here.
#[test]
fn the_committed_mutation_audit_is_of_spec_as_it_is() {
    let result = committed();
    assert_eq!(result["format"], FORMAT);
    let spec = spec_dir();
    assert_eq!(
        result["ess"],
        pinned_ess(&spec),
        "the audit ran with another ess release than spec/ess-inputs.yaml requires: run `task slow`"
    );
    assert_eq!(
        result["sources_digest"],
        sources_digest(&spec),
        "{RESULT} is stale: spec/ changed since the mutation audit; run `task slow` and commit the result"
    );
}

/// A copy of `spec/` under the target directory, named `name`.
fn spec_copy(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let spec = spec_dir();
    let mut found = Vec::new();
    files(&spec, &spec, &mut found);
    for (relative, path) in found {
        let to = dir.join(&relative);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("a directory");
        std::fs::copy(&path, &to).expect("a copy");
    }
    dir
}

/// The digest changes with the bytes of any file of `spec/`, with a file added, and with the
/// `ess` release it requires; a copy of `spec/` has the digest of `spec/`.
#[test]
fn the_digest_follows_every_file_of_spec_and_the_ess_pin() {
    let dir = spec_copy("mutation-audit-digest");
    let original = sources_digest(&spec_dir());
    assert_eq!(sources_digest(&dir), original);

    let scenario = dir.join("scenarios/a-retired-system-id-is-not-reintroduced.yaml");
    let text = std::fs::read_to_string(&scenario).expect("the scenario reads");
    std::fs::write(&scenario, format!("{text}\n")).expect("the scenario is written");
    let changed = sources_digest(&dir);
    assert_ne!(changed, original, "a changed scenario");
    std::fs::write(&scenario, &text).expect("the scenario is restored");
    assert_eq!(sources_digest(&dir), original);

    std::fs::write(dir.join("negative/extra.yaml"), "x: 1\n").expect("a new file");
    assert_ne!(sources_digest(&dir), original, "an added file");
    std::fs::remove_file(dir.join("negative/extra.yaml")).expect("removed");

    let inputs = dir.join("ess-inputs.yaml");
    let text = std::fs::read_to_string(&inputs).expect("ess-inputs.yaml reads");
    let pin = pinned_ess(&dir);
    std::fs::write(
        &inputs,
        text.replace(&format!("ess {pin}"), &format!("ess {pin}9")),
    )
    .expect("written");
    assert_eq!(pinned_ess(&dir), format!("{pin}9"));
    assert_ne!(sources_digest(&dir), original, "another ess release");
}

/// The committed report itself, with one mutant turned into a survivor.
fn planted_survivor() -> Value {
    let mut report = committed_report();
    report["counts"]["survived"] = json!(1);
    let mutants = report["mutants"].as_array_mut().expect("the mutants");
    let killed = mutants
        .iter_mut()
        .find(|m| m["verdict"] == "killed")
        .expect("a killed mutant");
    killed["verdict"] = json!("survived");
    report
}

/// A planted surviving mutant fails the audit: the assertion the test step runs on the committed
/// report refuses a report with one survivor, by its count and by its verdict alone.
#[test]
fn a_report_with_one_surviving_mutant_fails_the_audit() {
    assert!(
        findings(&committed_report()).is_empty(),
        "{:?}",
        findings(&committed_report())
    );
    let planted = planted_survivor();
    let found = findings(&planted);
    assert!(
        found.iter().any(|f| f.starts_with("a mutant survived")),
        "{found:?}"
    );
    assert!(
        found.iter().any(|f| f.starts_with("surviving mutants")),
        "{found:?}"
    );
    let mut by_verdict_only = planted;
    by_verdict_only["counts"]["survived"] = json!(0);
    assert!(!findings(&by_verdict_only).is_empty());
}

/// An `unobserved_field` site, a report without mutants and one without its list of unmutated
/// sites each fail the audit.
#[test]
fn an_unobserved_field_or_an_empty_report_fails_the_audit() {
    let mut report = committed_report();
    report["unmutated_sites"]
        .as_array_mut()
        .expect("the unmutated sites")
        .push(json!({"id": "planted", "reason": "unobserved_field"}));
    assert!(!findings(&report).is_empty());

    let mut report = committed_report();
    report["counts"]["mutants"] = json!(0);
    assert!(!findings(&report).is_empty());

    let mut report = committed_report();
    report
        .as_object_mut()
        .expect("an object")
        .remove("unmutated_sites");
    assert!(!findings(&report).is_empty());

    assert!(!findings(&json!({})).is_empty());
}

/// Each line of `text` that is code, not a comment, with its 0-based offset in `text`.
fn code_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split_inclusive('\n')
        .scan(0, |at, line| {
            let start = *at;
            *at += line.len();
            Some((start, line))
        })
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
}

/// Whether `line` holds the word [`AUDIT_WORD`] on its own (not `unmutated`, `mutated`).
fn names_the_audit(line: &str) -> bool {
    line.match_indices(AUDIT_WORD).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + AUDIT_WORD.len()..].chars().next();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        !word(before) && !word(after)
    })
}

/// The span of the body of `fn <name>(` in `source`: from its `{` to its matching `}`.
fn fn_body(source: &str, name: &str) -> std::ops::Range<usize> {
    let at = source
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("fn {name} is in the source"));
    let open = at + source[at..].find('{').expect("a body");
    let mut depth = 0usize;
    for (i, c) in source[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return open..open + i + 1;
                }
            }
            _ => {}
        }
    }
    panic!("fn {name} has no end")
}

/// The attribute and doc lines directly above the `fn` that encloses offset `at` of `source`.
fn attributes_of_enclosing_fn(source: &str, at: usize) -> Vec<&str> {
    let start = source[..at]
        .match_indices("\nfn ")
        .chain(source[..at].match_indices("\npub(crate) fn "))
        .map(|(i, _)| i + 1)
        .max()
        .expect("an enclosing fn");
    source[..start]
        .lines()
        .rev()
        .take_while(|line| line.starts_with("#[") || line.starts_with("///"))
        .collect()
}

/// Every `.rs` file under `crates/*/src` and `crates/*/tests`.
fn rust_sources() -> Vec<(String, String)> {
    let root = crate_dir().join("../..");
    let mut sources = Vec::new();
    for krate in std::fs::read_dir(root.join("crates")).expect("crates/ reads") {
        let krate = krate.expect("an entry").path();
        for part in ["src", "tests"] {
            let dir = krate.join(part);
            if !dir.is_dir() {
                continue;
            }
            let mut found = Vec::new();
            files(&root, &dir, &mut found);
            for (relative, path) in found {
                if relative.ends_with(".rs") {
                    let text = std::fs::read_to_string(&path).expect("a source reads");
                    sources.push((relative, text));
                }
            }
        }
    }
    sources
}

/// The acceptance of story `audit-once`: with `spec/` unchanged, `task check` starts no `ess
/// verify conform mutate` process. No command `task check` runs (through every task it calls)
/// names the audit; the only code that names it is the body of `regenerate` in this module, and
/// only ignored tests call `regenerate`, which `task check` never runs (R28 (1),
/// `load_speed::task_slow_runs_the_benchmark_and_task_check_does_not`). `task slow` runs the
/// audit as a step after the benchmark.
#[test]
fn task_check_starts_no_mutation_audit_and_task_slow_runs_it() {
    let taskfile = taskfile();
    let check = expanded(&taskfile, "check");
    let named: Vec<&String> = check.iter().filter(|l| names_the_audit(l)).collect();
    assert!(named.is_empty(), "task check runs the audit: {named:?}");

    let (slow, _) = task_parts(&taskfile, "slow");
    let step = slow
        .iter()
        .position(|line| {
            line.contains("cargo nextest run")
                && line.contains("--run-ignored only")
                && line.contains(&format!("test(=mutation_audit::{REGENERATE})"))
        })
        .unwrap_or_else(|| panic!("task slow runs {REGENERATE}: {slow:?}"));
    assert!(step > 0, "the audit runs after the benchmark: {slow:?}");

    let this = "crates/topospec-core/tests/mutation_audit.rs";
    let mut outside = Vec::new();
    let mut here = Vec::new();
    for (path, text) in rust_sources() {
        for (at, line) in code_lines(&text) {
            if names_the_audit(line) {
                if path == this {
                    here.push(at);
                } else {
                    outside.push(format!("{path}: {}", line.trim()));
                }
            }
        }
    }
    assert!(
        outside.is_empty(),
        "code outside {this} runs the mutation audit: {outside:?}"
    );
    let source = std::fs::read_to_string(crate_dir().join("tests/mutation_audit.rs"))
        .expect("this module reads");
    let source = source.as_str();
    let body = fn_body(source, "regenerate");
    assert!(
        !here.is_empty() && here.iter().all(|at| body.contains(at)),
        "{this} names the audit outside fn regenerate"
    );
    // Spelled in two parts, so that this line is not a call.
    let call = format!("{}(", "regenerate");
    let calls: Vec<usize> = code_lines(source)
        .flat_map(|(start, line)| line.match_indices(&call).map(move |(at, _)| start + at))
        .filter(|at| !source[..*at].ends_with("fn "))
        .collect();
    assert!(!calls.is_empty(), "the slow lane calls regenerate");
    for at in calls {
        let attributes = attributes_of_enclosing_fn(source, at);
        assert!(
            attributes.iter().any(|a| a.starts_with("#[ignore = "))
                && attributes.contains(&"#[test]"),
            "regenerate is called from a test that is not ignored: {attributes:?}"
        );
    }
}

/// The source check finds the word of the audit in code and nowhere else.
#[test]
fn names_the_audit_reads_the_word_alone() {
    let word = AUDIT_WORD;
    assert!(names_the_audit(&format!("        \"{word}\",")));
    assert!(names_the_audit(&format!(
        "ess verify conform {word} --path ."
    )));
    assert!(!names_the_audit(r#"report["unmutated_sites"]"#));
    assert!(!names_the_audit(&format!("a {word}d field")));
    let text = format!("a\n  // {word}\nb {word}\n");
    let lines: Vec<&str> = code_lines(&text).map(|(_, l)| l).collect();
    assert_eq!(lines, ["a\n".to_string(), format!("b {word}\n")]);
}
