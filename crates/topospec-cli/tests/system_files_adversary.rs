//! Adversarial cases for `topospec validate` over system files: docs/format.md § System files and
//! design § 22 R12 (2) say a finding in a system file has the path `$.system_files[<name>]` in
//! place of `$`, and that IDs are unique across all files (TS001). These cases drive the command
//! with findings the resolver makes, not the loader, inside a system file.

use std::path::{Path, PathBuf};
use std::process::Command;

const ECOSYSTEM: &str = "schema: topospec/0.1
ecosystem:
  id: demo
system_files:
  - one.yaml
  - two.yaml
";

/// A system file with one system `demo:<id>` whose domain is `domain`.
fn system_file(id: &str, domain: &str) -> String {
    format!(
        "schema: topospec/0.1
systems:
  - id: demo:{id}
    kind: library
    domain: {domain}
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Read the nouns
"
    )
}

/// A fresh directory under the target's scratch directory holding `files` (path, text).
fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("system-files-adversary")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("removes the old tree");
    }
    std::fs::create_dir_all(&root).expect("creates the root");
    for (path, text) in files {
        std::fs::write(root.join(path), text).expect("writes");
    }
    root
}

/// The stderr lines of `topospec validate` on `root/ecosystem.yaml`, which must exit 2.
fn refused(root: &Path) -> Vec<String> {
    let spec = root.join("ecosystem.yaml");
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(["validate", "--spec", spec.to_str().unwrap()])
        .output()
        .expect("run topospec");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    stderr.lines().map(str::to_string).collect()
}

/// An ID that is not an ID, in a system file: the finding names the system file, as every
/// loader finding in a system file does.
#[test]
fn an_id_chars_finding_in_a_system_file_names_the_file() {
    let root = tree(
        "id-chars",
        &[
            ("ecosystem.yaml", ECOSYSTEM),
            ("one.yaml", &system_file("alpha", "systems")),
            ("two.yaml", &system_file("beta", "\"bad domain\"")),
        ],
    );
    let lines = refused(&root);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("TS-ID-CHARS $.system_files[two.yaml].systems[demo:beta].domain: "),
        "{lines:?}"
    );
}

/// One ID declared in two system files: TS001, at the first of its locations, which is a place
/// in a system file. `$.systems[demo:alpha]` names a list the ecosystem file does not have.
#[test]
fn a_duplicate_id_across_system_files_names_a_system_file() {
    let root = tree(
        "duplicate",
        &[
            ("ecosystem.yaml", ECOSYSTEM),
            ("one.yaml", &system_file("alpha", "systems")),
            ("two.yaml", &system_file("alpha", "engineering")),
        ],
    );
    assert_eq!(
        refused(&root),
        ["TS001 $.system_files[one.yaml].systems[demo:alpha]: ID `demo:alpha` is declared 2 times"]
    );
}
