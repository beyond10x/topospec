//! Adversarial cases for `topospec validate`: a failure to write the output is an exit code of
//! design § 12.2, never a panic (exit 101).

use std::fs::OpenOptions;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// `--digest` with stdout on a device that refuses every write (`/dev/full`, as a full disk or a
/// closed pipe would): the command reports and exits with a § 12.2 code instead of panicking.
#[test]
fn a_digest_that_cannot_be_written_exits_without_a_panic() {
    let spec =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/validate/pass-minimal.yaml");
    let full = OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(["validate", "--spec", spec.to_str().unwrap(), "--digest"])
        .stdout(Stdio::from(full))
        .stderr(Stdio::piped())
        .output()
        .expect("run topospec");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        matches!(output.status.code(), Some(2) | Some(4)),
        "exit {:?}: {stderr}",
        output.status.code()
    );
    assert!(!stderr.contains("panicked"), "{stderr}");
}
