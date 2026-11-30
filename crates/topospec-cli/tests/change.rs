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

/// The codes `topospec change validate` can print: the loader's and resolver's,
/// TS-STALE-BASE and TS-CONSUMER-REFERENCE. Longest first, so a fixture name is matched by its
/// whole code. A fixture is a change file, `<name>.yaml`, or a directory `<name>/`.
fn code_of(name: &str) -> String {
    let stem = name
        .strip_prefix("fail-")
        .map(|n| n.strip_suffix(".yaml").unwrap_or(n))
        .unwrap_or_else(|| panic!("{name} is neither pass-* nor fail-<code>*"));
    let mut known: Vec<&str> = topospec_core::model::Code::ALL
        .iter()
        .map(|c| c.as_str())
        .chain([
            topospec_core::change::STALE_BASE,
            topospec_core::change::CONSUMER_REFERENCE,
        ])
        .collect();
    known.sort_by_key(|c| std::cmp::Reverse(c.len()));
    known
        .into_iter()
        .find(|code| stem == *code || stem.starts_with(&format!("{code}-")))
        .unwrap_or_else(|| panic!("{name} names no code"))
        .to_string()
}

/// `topospec change validate` on the fixture `name` of `fixtures/change/`: a change file is read
/// against `fixtures/b10x/ecosystem.yaml`; a directory holds its own `ecosystem.yaml` and
/// `change.yaml`.
fn run_fixture(name: &str) -> Output {
    let dir = fixtures().join("change").join(name);
    if !dir.is_dir() {
        return change_validate(name);
    }
    topospec(&[
        "change",
        "validate",
        "--spec",
        &dir.join("ecosystem.yaml").to_string_lossy(),
        "--file",
        &dir.join("change.yaml").to_string_lossy(),
    ])
}

/// Every `fixtures/change/pass-*` exits 0. Every `fail-<code>*` prints only `<code>` findings on
/// stderr: a finding of the change exits 2 with nothing on stdout, and `TS-CONSUMER-REFERENCE`,
/// an enforced violation of the post-state (design § 12.2), exits 1 with the post-state digest
/// and the diff on stdout.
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
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("fail-TS-CONSUMER-REFERENCE")),
        "{names:?}"
    );
    for name in &names {
        let output = run_fixture(name);
        if name.starts_with("pass-") {
            assert_eq!(output.status.code(), Some(0), "{name}: {}", stderr(&output));
            continue;
        }
        let code = code_of(name);
        let text = stderr(&output);
        assert!(!text.is_empty(), "{name} prints no finding");
        if code == topospec_core::change::CONSUMER_REFERENCE {
            assert_eq!(output.status.code(), Some(1), "{name}: {text}");
            assert!(
                stdout(&output).starts_with("post-state sha256:"),
                "{name}: {}",
                stdout(&output)
            );
            for line in text.lines() {
                assert!(
                    line.starts_with(&format!("{code} $.relationships[")),
                    "{name}: {line}"
                );
            }
            continue;
        }
        assert_eq!(output.status.code(), Some(2), "{name}: {text}");
        assert!(output.stdout.is_empty(), "{name}: {}", stdout(&output));
        for line in text.lines() {
            assert!(
                line.starts_with(&format!("{code} $.change")),
                "{name}: {line}"
            );
        }
    }
}

/// Decision 6 of the fixes of story `relocation-change` (design § 11.2 Relocate, § 22 R18 (11)):
/// the fixture's relationship `demo:docs-link` names the artifact at Alpha's old locator; the
/// relocation is reported as a consumer reference naming the relationship and the old locator,
/// exit 1, and the post-state and its diff are printed.
#[test]
fn a_consumer_reference_to_the_old_locator_is_exit_1_naming_the_relationship() {
    let output = run_fixture("fail-TS-CONSUMER-REFERENCE");
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stderr(&output),
        "TS-CONSUMER-REFERENCE $.relationships[demo:docs-link].target: relationship `demo:docs-link` names the artifact `https://example.org/demo/alpha`, which the change relocates to `https://example.org/elsewhere/alpha`\n"
    );
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("post-state sha256:"), "{text}");
    assert_eq!(
        &lines[1..],
        [
            "bindings changed: 1",
            "  demo:alpha/repository locator https://example.org/demo/alpha -> https://example.org/elsewhere/alpha",
            "systems changed: 0",
            "edges changed: 0",
        ],
        "{text}"
    );
}

/// Decision 5 of the fixes (design § 22 R18 (10)): `topospec validate --digest` prints the digest
/// of a topology with a build cycle, so a change to it names that digest as its base; the
/// change applies, its post-state keeps the cycle, and the run exits 1 with the post-state and
/// the diff on stdout.
#[test]
fn a_change_to_a_topology_with_a_cycle_names_its_base_from_validate() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("change-cycle-base");
    std::fs::create_dir_all(&dir).unwrap();
    let spec = dir.join("ecosystem.yaml");
    std::fs::write(
        &spec,
        "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - {id: demo:a, kind: library, domain: systems, lifecycle: experimental, owner: demo:o, purpose: A, bindings: [{id: demo:a/repository, kind: repository, locator: https://example.org/demo/a}]}
  - {id: demo:b, kind: library, domain: systems, lifecycle: experimental, owner: demo:o, purpose: B}
relationships:
  - {id: demo:ab, type: build_depends_on, source: {kind: system, id: demo:a}, target: {kind: system, id: demo:b}}
  - {id: demo:ba, type: build_depends_on, source: {kind: system, id: demo:b}, target: {kind: system, id: demo:a}}
",
    )
    .unwrap();
    let spec = spec.to_string_lossy().into_owned();
    let validate = topospec(&["validate", "--spec", &spec, "--digest"]);
    assert_eq!(validate.status.code(), Some(1), "{}", stderr(&validate));
    let base = stdout(&validate);
    let base = base.trim();
    assert!(base.starts_with("sha256:"), "{validate:?}");
    let change = dir.join("change.yaml");
    std::fs::write(
        &change,
        format!(
            "schema: topospec/0.1\nchange:\n  id: demo:relocate\n  base_revision: {base}\n  actor: demo:maintainers\n  operations:\n    - op: relocate\n      system: demo:a\n      from: https://example.org/demo/a\n      to: https://example.org/elsewhere/a\n"
        ),
    )
    .unwrap();
    let output = topospec(&[
        "change",
        "validate",
        "--spec",
        &spec,
        "--file",
        &change.to_string_lossy(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stderr(&output), stderr(&validate));
    assert!(
        stdout(&output).starts_with("post-state sha256:"),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("bindings changed: 1\n"),
        "{}",
        stdout(&output)
    );
}

/// Decision 1 of the fixes (design § 22 R18 (7)): a spec that does not load is refused by
/// `topospec change validate` with the lines `topospec validate` prints for it, in the loader's
/// typed order (code, path, message), not sorted as text: `$.systems[demo:a]` comes before
/// `$.systems[demo:a].bindings[demo:y]`, which a text sort puts first (`.` sorts before `:`).
#[test]
fn a_spec_that_does_not_load_prints_the_lines_validate_prints() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("change-loader-order");
    std::fs::create_dir_all(&dir).unwrap();
    let spec = dir.join("ecosystem.yaml");
    std::fs::write(
        &spec,
        "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - {id: demo:a, kind: runtime, domain: systems, lifecycle: experimental, owner: demo:o, purpose: A, bindings: [{id: demo:y, kind: repository, locator: https://example.org/a}]}
  - {id: demo:a, kind: runtime, domain: systems, lifecycle: experimental, owner: demo:o, purpose: B, bindings: [{id: demo:y, kind: repository, locator: https://example.org/b}]}
",
    )
    .unwrap();
    let spec = spec.to_string_lossy().into_owned();
    let validate = topospec(&["validate", "--spec", &spec]);
    assert_eq!(validate.status.code(), Some(2), "{}", stderr(&validate));
    assert_eq!(
        stderr(&validate),
        "TS001 $.systems[demo:a]: ID `demo:a` is declared 2 times\nTS001 $.systems[demo:a].bindings[demo:y]: ID `demo:y` is declared 2 times\n"
    );
    let output = topospec(&[
        "change",
        "validate",
        "--spec",
        &spec,
        "--file",
        &fixture("change/pass-relocate-weft.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stderr(&output), stderr(&validate));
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
