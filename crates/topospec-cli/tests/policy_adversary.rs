//! Adversarial command-line cases of `topospec validate` and its policies (story
//! `boundary-policies`): the order of the finding lines that `docs/policy.md` documents.

use std::path::PathBuf;
use std::process::Command;

const DOCUMENT: &str = "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - {id: demo:kernel, kind: runtime, domain: systems, layer: primitives, lifecycle: experimental, owner: demo:o, purpose: Run}
  - {id: demo:engine, kind: runtime, domain: systems, layer: execution, lifecycle: experimental, owner: demo:o, purpose: Schedule}
relationships:
  - {id: demo:kernel-builds-on-engine, type: build_depends_on, source: {kind: system, id: demo:kernel}, target: {kind: system, id: demo:engine}}
policies:
  - {id: demo:p, select: {source_layer: primitives, edge_types: [build_depends_on]}, assert: {target_layers: [semantics, primitives]}, severity: error, mode: report, explanation: Primitives build down.}
  - {id: demo:p-x, select: {source_layer: primitives, edge_types: [build_depends_on]}, assert: {target_layers: [semantics, primitives]}, severity: error, mode: report, explanation: Primitives build down too.}
";

/// `docs/policy.md` § Predicates: "Each finding is one line, `<code> $.policies[<policy ID>]:
/// <message>`, sorted by code, policy and message", and `topospec_core::policy::evaluate` returns
/// them in that order (`demo:p` before `demo:p-x`). `topospec validate` sorts the rendered lines
/// as text instead, where `-` (0x2D) sorts before `]` (0x5D), so the policy `demo:p-x` comes
/// before `demo:p`. The same holds for any policy ID that extends another by `-`, `.`, `/` or `:`.
#[test]
fn validate_prints_policy_findings_sorted_by_policy_id_as_documented() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("policy-adversary-order");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ecosystem.yaml");
    std::fs::write(&path, DOCUMENT).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(["validate", "--spec", path.to_str().unwrap()])
        .output()
        .expect("run topospec");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let message = "demo:kernel (primitives) depends on demo:engine (execution) in the projection of build_depends_on; primitives may depend on semantics, primitives";
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        format!("TS004 $.policies[demo:p]: {message}\nTS004 $.policies[demo:p-x]: {message}\n")
    );
}
