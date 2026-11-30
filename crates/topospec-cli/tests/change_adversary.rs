//! Adversarial cases of `topospec change validate` (story `relocation-change`, `docs/change.md`,
//! design § 22 R18): the post-state is checked "as `topospec validate` checks a topology".

use std::path::PathBuf;
use std::process::{Command, Output};

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// `docs/change.md` and R18 (3): the post-state is checked as `topospec validate` checks a
/// topology and its lines are printed as `graph.md` and `policy.md` print them. `policy.md` (and
/// the test `validate_prints_the_built_in_lines_first_then_the_findings_in_evaluate_order`) fix
/// that order: the built-in TS003 lines first, then the policy findings in `evaluate` order, not
/// sorted as text. A relocation changes no edge, so the post-state's lines are the pre-state's,
/// and `topospec change validate` must print the same lines in the same order as `topospec
/// validate` does on the spec it was given.
#[test]
fn change_validate_prints_the_post_state_lines_in_the_order_validate_prints_them() {
    let spec = "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - {id: demo:kernel, kind: runtime, domain: systems, layer: primitives, lifecycle: experimental, owner: demo:o, purpose: Run, bindings: [{id: demo:kernel/repository, kind: repository, locator: https://example.org/demo/kernel}]}
  - {id: demo:engine, kind: runtime, domain: systems, layer: execution, lifecycle: experimental, owner: demo:o, purpose: Schedule}
relationships:
  - {id: demo:up, type: build_depends_on, source: {kind: system, id: demo:kernel}, target: {kind: system, id: demo:engine}}
  - {id: demo:down, type: build_depends_on, source: {kind: system, id: demo:engine}, target: {kind: system, id: demo:kernel}}
policies:
  - {id: demo:b-x, select: {source_layer: primitives, edge_types: [build_depends_on]}, assert: {target_layers: [primitives]}, severity: error, mode: report, explanation: E}
  - {id: demo:b, select: {source_layer: primitives, edge_types: [build_depends_on]}, assert: {target_layers: [primitives]}, severity: error, mode: report, explanation: E}
  - {id: demo:a, select: {edge_types: [build_depends_on]}, assert: {graph: acyclic}, severity: error, mode: report, explanation: E}
";
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("change-adversary-line-order");
    std::fs::create_dir_all(&dir).unwrap();
    let spec_path = dir.join("ecosystem.yaml");
    std::fs::write(&spec_path, spec).unwrap();
    let base = topospec_core::load::load_and_resolve_file(&spec_path)
        .expect("the spec resolves")
        .topology
        .digest();
    let change = format!(
        "schema: topospec/0.1
change:
  id: demo:relocate-kernel
  base_revision: {base}
  actor: demo:maintainers
  operations:
    - op: relocate
      system: demo:kernel
      from: https://example.org/demo/kernel
      to: https://example.org/elsewhere/kernel
"
    );
    let change_path = dir.join("change.yaml");
    std::fs::write(&change_path, change).unwrap();

    let validate = topospec(&["validate", "--spec", spec_path.to_str().unwrap()]);
    assert_eq!(validate.status.code(), Some(1), "{}", stderr(&validate));
    let changed = topospec(&[
        "change",
        "validate",
        "--spec",
        spec_path.to_str().unwrap(),
        "--file",
        change_path.to_str().unwrap(),
    ]);
    assert_eq!(changed.status.code(), Some(1), "{}", stderr(&changed));
    assert_eq!(
        stderr(&changed),
        stderr(&validate),
        "a relocation changes no finding, and the post-state is checked and printed as validate does"
    );
}
