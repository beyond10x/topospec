//! Adversarial cases for the split of `spec/` into blocks (design § 22 R13), read against the
//! tree: what R13 states about the pack has to hold for the pack it describes.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The row R13 of design § 22.
fn r13_row() -> String {
    let path = repo_root().join("docs/design/topospec-v0.1.md");
    let design = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()));
    design
        .lines()
        .find(|line| line.starts_with("| R13 |"))
        .expect("design § 22 has row R13")
        .to_string()
}

/// R13 (4) names the manifest `ci/pack-manifest.yaml` because "its name does not start with
/// `metaspec`, a name a pack directory may not hold". The pack directory is the repository
/// (`metaspec pack check --manifest ci/pack-manifest.yaml --pack .`, the story's acceptance), so
/// while R13 states that rule, no committed file of the repository has a name starting with
/// `metaspec`.
#[test]
fn no_file_of_the_pack_directory_has_a_name_r13_says_a_pack_may_not_hold() {
    let row = r13_row();
    if !row.contains("does not start with `metaspec`") {
        return;
    }
    let output = Command::new("git")
        .current_dir(repo_root())
        .args(["ls-files", "-z"])
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let listed = String::from_utf8_lossy(&output.stdout).into_owned();
    let held: Vec<&str> = listed
        .split('\0')
        .filter(|path| {
            path.rsplit('/')
                .next()
                .is_some_and(|name| name.starts_with("metaspec"))
        })
        .collect();
    assert!(
        held.is_empty(),
        "design § 22 R13 (4) says a pack directory may not hold a name that starts with \
         `metaspec`, and the pack directory `.` holds {held:?}"
    );
}
