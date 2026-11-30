//! Command-line tests of what `topospec_core::change` does: `topospec change validate --spec
//! <file> --file <change>` applies a change in memory at its base revision and prints the
//! post-state digest and the diff of bindings, systems and edges (design § 11.2, § 12.2).

use std::path::PathBuf;
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn fixture(name: &str) -> String {
    fixtures().join(name).to_string_lossy().into_owned()
}

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn change_validate(file: &str) -> Output {
    topospec(&[
        "change",
        "validate",
        "--spec",
        &fixture("b10x/ecosystem.yaml"),
        "--file",
        &fixture(&format!("change/{file}")),
    ])
}

/// The acceptance of story `relocation-change`: the relocation of Weft exits 0, and its diff
/// names one binding changed, zero systems changed and zero edges changed.
#[test]
fn the_weft_relocation_changes_one_binding_no_system_and_no_edge() {
    let output = change_validate("pass-relocate-weft.yaml");
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines[0].starts_with("post-state sha256:"),
        "the first line is the post-state digest: {text}"
    );
    assert_eq!(
        &lines[1..],
        [
            "bindings changed: 1",
            "  b10x:weft/repository locator https://github.com/beyond10x/weft -> https://github.com/weft-systems/weft",
            "systems changed: 0",
            "edges changed: 0",
        ],
        "{text}"
    );
    let base = topospec(&[
        "validate",
        "--spec",
        &fixture("b10x/ecosystem.yaml"),
        "--digest",
    ]);
    assert_ne!(
        lines[0].trim_start_matches("post-state "),
        stdout(&base).trim(),
        "the post-state is another revision"
    );
}

/// The codes `topospec change validate` can print: the loader's and resolver's, and
/// TS-STALE-BASE. Longest first, so a fixture name is matched by its whole code.
fn code_of(name: &str) -> String {
    let stem = name
        .strip_prefix("fail-")
        .and_then(|n| n.strip_suffix(".yaml"))
        .unwrap_or_else(|| panic!("{name} is neither pass-* nor fail-<code>*"));
    let mut known: Vec<&str> = topospec_core::model::Code::ALL
        .iter()
        .map(|c| c.as_str())
        .chain([topospec_core::change::STALE_BASE])
        .collect();
    known.sort_by_key(|c| std::cmp::Reverse(c.len()));
    known
        .into_iter()
        .find(|code| stem == *code || stem.starts_with(&format!("{code}-")))
        .unwrap_or_else(|| panic!("{name} names no code"))
        .to_string()
}

/// Every `fixtures/change/pass-*.yaml` exits 0 and every `fail-<code>*.yaml` exits 2 printing
/// only `<code>` findings, with nothing on stdout.
#[test]
fn each_change_fixture_passes_or_fails_with_its_code() {
    let mut names: Vec<String> = std::fs::read_dir(fixtures().join("change"))
        .expect("fixtures/change/ exists")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    assert!(
        names.iter().any(|n| n.starts_with("fail-TS-STALE-BASE")),
        "{names:?}"
    );
    assert!(
        names.iter().any(|n| n.starts_with("fail-TS002-")),
        "{names:?}"
    );
    for name in &names {
        let output = change_validate(name);
        if name.starts_with("pass-") {
            assert_eq!(output.status.code(), Some(0), "{name}: {}", stderr(&output));
            continue;
        }
        let code = code_of(name);
        assert_eq!(output.status.code(), Some(2), "{name}: {}", stderr(&output));
        assert!(output.stdout.is_empty(), "{name}: {}", stdout(&output));
        let text = stderr(&output);
        assert!(!text.is_empty(), "{name} prints no finding");
        for line in text.lines() {
            assert!(
                line.starts_with(&format!("{code} $.change")),
                "{name}: {line}"
            );
        }
    }
}

#[test]
fn change_validate_refuses_missing_and_unknown_arguments_with_exit_2() {
    for args in [
        vec!["change"],
        vec!["change", "apply"],
        vec!["change", "validate"],
        vec!["change", "validate", "--spec", "x.yaml"],
        vec!["change", "validate", "--file", "x.yaml"],
        vec![
            "change", "validate", "--spec", "a", "--file", "b", "--colour",
        ],
    ] {
        let output = topospec(&args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("usage: topospec change validate"),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

/// A spec that does not load is refused with its own findings, exit 2, before the change is
/// read.
#[test]
fn a_spec_that_does_not_load_is_exit_2_with_its_findings() {
    let output = topospec(&[
        "change",
        "validate",
        "--spec",
        &fixture("validate/fail-TS001.yaml"),
        "--file",
        &fixture("change/pass-relocate-weft.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).starts_with("TS001 "), "{}", stderr(&output));
}
