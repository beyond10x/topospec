//! Adversarial cases for the split of `spec/` into blocks (design § 22 R13), read against the
//! tree: what R13 states about the pack has to hold for the pack it describes.

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The names MetaSpec's pack-directory check refuses (design § 22 R13 (4)): `metaspec*.yaml`,
/// `metaspec*.yml` and `metaspec*.json`. MetaSpec 0.2.0's `pack check` does not enforce it.
fn is_refused_name(name: &str) -> bool {
    name.starts_with("metaspec")
        && [".yaml", ".yml", ".json"]
            .iter()
            .any(|extension| name.ends_with(extension))
}

/// Every file below `dir` whose name the pack-directory check refuses; `target/` and `.git/`
/// at the root are not part of the pack.
fn refused_files(root: &Path, dir: &Path, found: &mut Vec<String>) {
    let entries =
        std::fs::read_dir(dir).unwrap_or_else(|error| panic!("{} reads: {error}", dir.display()));
    for entry in entries {
        let entry = entry.expect("a readable directory entry");
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if dir == root && (name == "target" || name == ".git") {
            continue;
        }
        let kind = entry.file_type().expect("a file type");
        if kind.is_dir() {
            refused_files(root, &path, found);
        } else if is_refused_name(&name) {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            found.push(relative.display().to_string());
        }
    }
}

/// The pack directory of the story's acceptance run is the repository
/// (`metaspec pack check --manifest ci/pack-manifest.yaml --pack .`), so the repository holds no
/// file MetaSpec's pack-directory check refuses, which is why the draft manifest is
/// `ci/pack-manifest.yaml`. A `.md` file whose name starts with `metaspec` is allowed.
#[test]
fn no_file_of_the_pack_directory_is_named_metaspec_yaml_yml_or_json() {
    let root = repo_root();
    let mut found = Vec::new();
    refused_files(&root, &root, &mut found);
    found.sort();
    assert!(
        found.is_empty(),
        "design § 22 R13 (4): a pack directory holds no file named `metaspec*.yaml`, \
         `metaspec*.yml` or `metaspec*.json`, and the pack directory `.` holds {found:?}"
    );
}

/// The rule itself: the refused names and the names beside them that stay allowed.
#[test]
fn the_pack_directory_rule_refuses_exactly_metaspec_yaml_yml_and_json() {
    for name in [
        "metaspec.yaml",
        "metaspec.yml",
        "metaspec.json",
        "metaspec-pack.yaml",
    ] {
        assert!(is_refused_name(name), "{name} is refused");
    }
    for name in [
        "metaspec-pack-answers.md",
        "pack-manifest.yaml",
        "my-metaspec.yaml",
        "metaspec.yaml.bak",
    ] {
        assert!(!is_refused_name(name), "{name} is allowed");
    }
}
