//! The acceptance of story `declared-lifecycle` (design § 22 R30, `docs/format.md` "Declared
//! lifecycle"): one table over `fixtures/declared-lifecycle/`, an ecosystem that declares eight
//! system states, eleven transitions and the assessment `graduation`, and over copies of it made
//! here, each breaking one rule. The fixture passes `topospec validate --strict` and `topospec
//! change validate`; each copy exits 1 with a finding that names its rule (the code) and the file
//! that breaks it (the path).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/declared-lifecycle")
}

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Copies the tree `from` into `to`, replacing what `to` held.
fn copy_tree(from: &Path, to: &Path) {
    if to.exists() {
        fs::remove_dir_all(to).expect("remove an old copy");
    }
    fs::create_dir_all(to).expect("create the copy");
    for entry in fs::read_dir(from).expect("read the fixture") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy a file");
        }
    }
}

/// Which command a row runs over its tree.
#[derive(Clone, Copy, Debug)]
enum Run {
    /// `topospec validate --strict --spec ecosystem.yaml`.
    Validate,
    /// `topospec change validate --spec ecosystem.yaml --file changes/graduate-delta.yaml`.
    Change,
}

fn run(dir: &Path, how: Run) -> Output {
    let spec = dir.join("ecosystem.yaml");
    let spec = spec.to_str().expect("a UTF-8 path");
    match how {
        Run::Validate => topospec(&["validate", "--strict", "--spec", spec]),
        Run::Change => {
            let change = dir.join("changes/graduate-delta.yaml");
            topospec(&[
                "change",
                "validate",
                "--spec",
                spec,
                "--file",
                change.to_str().expect("a UTF-8 path"),
            ])
        }
    }
}

/// What a row changes in its copy of the fixture.
#[derive(Clone, Copy)]
enum Edit {
    /// The fixture itself.
    None,
    /// In the file, the first occurrence of the text replaced.
    Replace(&'static str, &'static str, &'static str),
    /// In the file, the line that is exactly the key and every line indented deeper below it
    /// removed.
    DropBlock(&'static str, &'static str),
}

/// One row: a copy of the fixture with its edit, the command, its exit status, and the start of
/// each finding line it must print (no other line): a code and the path of the file and field
/// that break the rule.
struct Row {
    name: &'static str,
    edit: Edit,
    run: Run,
    exit: i32,
    findings: &'static [&'static str],
}

const ROWS: &[Row] = &[
    Row {
        name: "fixture-validate",
        edit: Edit::None,
        run: Run::Validate,
        exit: 0,
        findings: &[],
    },
    Row {
        name: "fixture-change",
        edit: Edit::None,
        run: Run::Change,
        exit: 0,
        findings: &[],
    },
    Row {
        name: "undeclared-state",
        edit: Edit::Replace(
            "systems/steward.yaml",
            "lifecycle: maintained",
            "lifecycle: archived",
        ),
        run: Run::Validate,
        exit: 1,
        findings: &[
            "TS-LIFECYCLE-STATE $.system_files[systems/steward.yaml].systems[demo:zeta].lifecycle: ",
        ],
    },
    Row {
        name: "undeclared-assessment",
        edit: Edit::Replace(
            "systems/incubator.yaml",
            "{name: graduation, reading: later",
            "{name: readiness, reading: later",
        ),
        run: Run::Validate,
        exit: 1,
        findings: &[
            "TS-ASSESSMENT-NAME $.system_files[systems/incubator.yaml].systems[demo:beta].assessments[readiness].name: ",
        ],
    },
    Row {
        name: "undeclared-reading",
        edit: Edit::Replace("systems/incubator.yaml", "reading: later", "reading: soon"),
        run: Run::Validate,
        exit: 1,
        findings: &[
            "TS-ASSESSMENT-READING $.system_files[systems/incubator.yaml].systems[demo:beta].assessments[graduation].reading: ",
        ],
    },
    Row {
        name: "undeclared-transition",
        edit: Edit::Replace(
            "changes/graduate-delta.yaml",
            "to: graduated",
            "to: maintained",
        ),
        run: Run::Change,
        exit: 1,
        findings: &["TS-LIFECYCLE-TRANSITION $.change.operations[0].to: "],
    },
    Row {
        name: "default-lifecycle",
        edit: Edit::DropBlock("ecosystem.yaml", "  system_lifecycle:"),
        run: Run::Validate,
        exit: 1,
        findings: &[
            "TS-LIFECYCLE-STATE $.system_files[systems/incubator.yaml].systems[demo:delta].lifecycle: ",
            "TS-LIFECYCLE-STATE $.system_files[systems/steward.yaml].systems[demo:zeta].lifecycle: ",
        ],
    },
];

/// `text` without the line `key` and the lines indented deeper than it that follow it.
fn drop_block(text: &str, key: &str) -> String {
    let depth = key.len() - key.trim_start().len();
    let mut out = String::new();
    let mut inside = false;
    for line in text.lines() {
        if line == key {
            inside = true;
            continue;
        }
        if inside && line.len() - line.trim_start().len() > depth {
            continue;
        }
        inside = false;
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Applies `edit` to the copy in `dir`.
/// The digest `topospec approval digest --change` prints for the change file at `path`.
fn change_digest(path: &Path) -> String {
    let output = topospec(&["approval", "digest", "--change", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let printed = text(&output.stdout);
    printed
        .split_whitespace()
        .nth(2)
        .unwrap_or_else(|| panic!("`change <id> <digest>`: {printed:?}"))
        .to_string()
}

/// Applies `edit` to the copy in `dir`. An approval names the digest of the change it approves,
/// so an edited change file is approved again: each approval's revision becomes the digest of the
/// edited change, and a row breaks one rule only.
fn apply(dir: &Path, name: &str, edit: Edit) {
    let (file, after) = match edit {
        Edit::None => return,
        Edit::Replace(file, from, to) if file.starts_with("changes/") => {
            let path = dir.join(file);
            let approved = change_digest(&path);
            let before = fs::read_to_string(&path).expect("read the file to edit");
            assert!(before.contains(from), "{name}: {file} holds no `{from}`");
            fs::write(&path, before.replacen(from, to, 1)).expect("write the edited file");
            let edited = change_digest(&path);
            let after = fs::read_to_string(&path).expect("read the edited file");
            assert!(
                after.contains(&format!("revision: {approved}\n")),
                "{name}: no approval of {file} names its digest {approved}"
            );
            (
                file,
                after.replace(
                    &format!("revision: {approved}\n"),
                    &format!("revision: {edited}\n"),
                ),
            )
        }
        Edit::Replace(file, from, to) => {
            let before = fs::read_to_string(dir.join(file)).expect("read the file to edit");
            assert!(before.contains(from), "{name}: {file} holds no `{from}`");
            (file, before.replacen(from, to, 1))
        }
        Edit::DropBlock(file, key) => {
            let before = fs::read_to_string(dir.join(file)).expect("read the file to edit");
            let after = drop_block(&before, key);
            assert!(
                before.lines().any(|line| line == key) && !after.contains("transitions:"),
                "{name}: the block `{key}` of {file} is not dropped:\n{after}"
            );
            (file, after)
        }
    };
    fs::write(dir.join(file), after).expect("write the edited file");
}

#[test]
fn the_declared_lifecycle_passes_and_each_broken_copy_names_its_rule_and_file() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("declared-lifecycle");
    let mut failures = Vec::new();
    for row in ROWS {
        let dir = root.join(row.name);
        copy_tree(&fixture(), &dir);
        apply(&dir, row.name, row.edit);
        let output = run(&dir, row.run);
        let stderr = text(&output.stderr);
        let lines: Vec<&str> = stderr.lines().collect();
        let code = output.status.code();
        let mut problems = Vec::new();
        if code != Some(row.exit) {
            problems.push(format!("exit {code:?}, expected {}", row.exit));
        }
        for expected in row.findings {
            if !lines.iter().any(|line| line.starts_with(expected)) {
                problems.push(format!("no line starting `{expected}`"));
            }
        }
        if lines.len() != row.findings.len() {
            problems.push(format!(
                "{} lines, expected {}",
                lines.len(),
                row.findings.len()
            ));
        }
        if !problems.is_empty() {
            failures.push(format!(
                "{} ({:?}): {}\nstderr:\n{stderr}stdout:\n{}",
                row.name,
                row.run,
                problems.join("; "),
                text(&output.stdout)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// The commands besides `validate` and `change validate` that read a topology: `topospec check`
/// in both forms, `topospec graph` in both formats and `topospec discover` with both adapters.
const READERS: &[&str] = &[
    "check-text",
    "check-json",
    "graph-parts-links",
    "graph-mermaid",
    "discover-github",
    "discover-cargo",
];

/// The arguments `reader` runs with over `spec`, in the copy `dir`. `discover` replays a recording
/// that does not exist and makes no network request: it reads its spec before the recording, so a
/// spec it refuses is refused first. The cargo adapter's GitHub observations do not exist either,
/// and are read after the spec.
fn reader_args(reader: &str, spec: &str, dir: &Path) -> Vec<String> {
    let output = dir.join("discover-output.json");
    let output = output.to_str().expect("a UTF-8 path");
    let replay = dir.join("no-recording");
    let replay = replay.to_str().expect("a UTF-8 path");
    let args: Vec<&str> = match reader {
        "check-text" => vec!["check", "--format", "text"],
        "check-json" => vec!["check", "--strict", "--format", "json"],
        "graph-parts-links" => vec!["graph", "--format", "parts-links"],
        "graph-mermaid" => vec!["graph", "--view", "build", "--format", "mermaid"],
        "discover-github" => vec![
            "discover",
            "--adapter",
            "github",
            "--output",
            output,
            "--replay",
            replay,
        ],
        "discover-cargo" => vec![
            "discover",
            "--adapter",
            "cargo",
            "--observations",
            replay,
            "--output",
            output,
            "--replay",
            replay,
        ],
        other => panic!("no reader {other}"),
    };
    args.into_iter()
        .chain(["--spec", spec])
        .map(String::from)
        .collect()
}

/// What `reader` refuses with, given the lines `validate` printed: `topospec check: ` before them
/// on stderr in the text form, `{"error": …}` holding them on stdout in the JSON form, and the
/// lines themselves on stderr from `graph` and `discover`.
fn refusal(reader: &str, output: &Output) -> String {
    match reader {
        "check-text" => text(&output.stderr).replacen("topospec check: ", "", 1),
        "check-json" => {
            let answer: serde_json::Value =
                serde_json::from_slice(&output.stdout).unwrap_or_default();
            match answer["error"].as_str() {
                Some(error) => format!("{error}\n"),
                None => text(&output.stdout),
            }
        }
        _ => text(&output.stderr),
    }
}

/// Design § 22 R30 (4): a topology `topospec validate` refuses for a system's state or
/// assessment is invalid input to every other command that reads a topology, as a state outside
/// the six of § 6.3 was before the declared lifecycle (TS-SCHEMA, exit 2). For each copy of the
/// table that `validate` refuses (whatever rule it breaks), `check`, `graph` and `discover` exit 2
/// with the finding lines `validate` prints, each naming the file of the system, and `discover`
/// writes nothing. Over the fixture itself no reader prints a lifecycle finding, and `check` and
/// `graph` do not refuse it (`discover` goes on to its missing recording and refuses that).
#[test]
fn every_reader_of_a_topology_refuses_what_validate_refuses_for_its_lifecycle() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("declared-lifecycle-readers");
    let refused: Vec<&Row> = ROWS
        .iter()
        .filter(|row| matches!(row.run, Run::Validate))
        .collect();
    assert_eq!(
        refused.iter().filter(|row| row.exit == 1).count(),
        4,
        "the table holds four copies validate refuses for their lifecycle"
    );
    let lifecycle_codes = [
        "TS-LIFECYCLE-STATE ",
        "TS-ASSESSMENT-NAME ",
        "TS-ASSESSMENT-READING ",
    ];
    let mut failures = Vec::new();
    for row in refused {
        let dir = root.join(row.name);
        copy_tree(&fixture(), &dir);
        apply(&dir, row.name, row.edit);
        let spec = dir.join("ecosystem.yaml");
        let spec = spec.to_str().expect("a UTF-8 path");
        let validate = text(&topospec(&["validate", "--spec", spec]).stderr);
        for reader in READERS {
            let args = reader_args(reader, spec, &dir);
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let output = topospec(&args);
            let code = output.status.code();
            let lines = refusal(reader, &output);
            if row.exit == 0 {
                let discover = reader.starts_with("discover");
                if (!discover && matches!(code, Some(2 | 4) | None))
                    || lines
                        .lines()
                        .any(|line| lifecycle_codes.iter().any(|c| line.starts_with(c)))
                {
                    failures.push(format!(
                        "{} ({reader}): exit {code:?} over the fixture\n{lines}",
                        row.name
                    ));
                }
                continue;
            }
            if code != Some(2) || lines != validate {
                failures.push(format!(
                    "{} ({reader}): exit {code:?}, expected 2 with the lines of validate:\n{validate}printed:\n{lines}",
                    row.name
                ));
            }
            if dir.join("discover-output.json").exists() {
                failures.push(format!("{} ({reader}): discover wrote an output", row.name));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// Every lifecycle code the core emits has its row in docs/format.md, and every code a row of the
/// table prints is one of them.
#[test]
fn each_lifecycle_code_has_its_row_in_the_format() {
    use topospec_core::lifecycle::{
        TS_ASSESSMENT_NAME, TS_ASSESSMENT_READING, TS_LIFECYCLE_STATE, TS_LIFECYCLE_TRANSITION,
    };
    let format =
        fs::read_to_string(fixture().join("../../docs/format.md")).expect("docs/format.md reads");
    let codes = [
        TS_ASSESSMENT_NAME,
        TS_ASSESSMENT_READING,
        TS_LIFECYCLE_STATE,
        TS_LIFECYCLE_TRANSITION,
    ];
    for code in codes {
        assert!(
            format.contains(&format!("\n| `{code}` | ")),
            "docs/format.md has no row for {code}"
        );
    }
    for row in ROWS {
        for line in row.findings {
            let code = line.split(' ').next().expect("a code");
            assert!(
                codes.contains(&code),
                "{}: {code} is no lifecycle code",
                row.name
            );
        }
    }
}

/// The change of the fixture is written against the fixture as it is: its base revision is the
/// digest `topospec validate --digest` prints.
#[test]
fn the_fixture_change_names_the_fixture_digest() {
    let spec = fixture().join("ecosystem.yaml");
    let output = topospec(&["validate", "--digest", "--spec", spec.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let digest = text(&output.stdout).trim().to_string();
    let change = fs::read_to_string(fixture().join("changes/graduate-delta.yaml"))
        .expect("the fixture's change");
    assert!(
        change.contains(&format!("base_revision: {digest}\n")),
        "the change is not based on {digest}"
    );
}
