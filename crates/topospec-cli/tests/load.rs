//! Command-line tests of what `topospec_core::load` and `topospec_core::resolve` do:
//! `topospec validate --spec <file>` exits 0 on every `fixtures/validate/pass-*.yaml` and exits 2
//! on every `fixtures/validate/fail-<code>.yaml`, printing `<code> <path>: <message>` lines.

use std::path::PathBuf;
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/validate")
}

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

/// The fixtures whose file name starts with `prefix`, sorted.
fn named(prefix: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(fixtures())
        .expect("fixtures/validate/ exists")
        .map(|e| e.expect("entry").path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(prefix))
        })
        .collect();
    paths.sort();
    paths
}

#[test]
fn validate_exits_0_on_every_pass_fixture() {
    let paths = named("pass-");
    assert!(paths.len() >= 3, "pass fixtures: {paths:?}");
    for path in paths {
        let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}: {stderr}",
            path.display()
        );
        assert!(stderr.is_empty(), "{}: {stderr}", path.display());
    }
}

#[test]
fn validate_exits_2_on_every_fail_fixture_printing_its_code() {
    let paths = named("fail-");
    assert!(paths.len() >= 7, "fail fixtures: {paths:?}");
    for path in paths {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let code = name
            .strip_prefix("fail-")
            .and_then(|n| n.strip_suffix(".yaml"))
            .expect("fail-<code>.yaml");
        let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{name}: {stderr}");
        assert!(output.stdout.is_empty(), "{name}: stdout is not empty");
        let lines: Vec<&str> = stderr.lines().collect();
        assert!(!lines.is_empty(), "{name}: no diagnostic");
        for line in &lines {
            assert!(
                line.starts_with(&format!("{code} $")) && line.contains(": "),
                "{name}: not a `{code} <path>: <message>` line: {line}"
            );
        }
    }
}

#[test]
fn the_acceptance_codes_each_have_a_fail_fixture() {
    for code in [
        "TS-DUPLICATE-KEY",
        "TS001",
        "TS-SCHEMA",
        "TS002",
        "TS-ALIAS-AMBIGUOUS",
        "TS-ALIAS-CYCLE",
        "TS-ID-CHARS",
        "TS-FILE",
        "TS-QUALIFIER",
    ] {
        assert!(
            fixtures().join(format!("fail-{code}.yaml")).is_file(),
            "no fail-{code}.yaml"
        );
    }
}

/// docs/format.md: each diagnostic code the loader and resolver can emit is a row of its table
/// and has its `fail-<code>.yaml`, except `TS-INPUT-SIZE`, whose 16 MiB input is built by its
/// tests. Read from the closed set of codes, so a new code without a row or a fixture is found.
#[test]
fn every_code_is_documented_and_has_a_fail_fixture() {
    let format = std::fs::read_to_string(fixtures().join("../../docs/format.md"))
        .expect("docs/format.md reads");
    for code in topospec_core::model::Code::ALL {
        let code = code.as_str();
        assert!(
            format.contains(&format!("| `{code}` |")),
            "docs/format.md has no row for {code}"
        );
        if code == "TS-INPUT-SIZE" {
            continue;
        }
        assert!(
            fixtures().join(format!("fail-{code}.yaml")).is_file(),
            "no fail-{code}.yaml"
        );
    }
}

#[test]
fn digest_prints_one_digest_the_same_for_both_orders() {
    let digest = |name: &str| {
        let path = fixtures().join(name);
        let output = topospec(&["validate", "--spec", path.to_str().unwrap(), "--digest"]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("utf-8")
    };
    let minimal = digest("pass-minimal.yaml");
    assert!(
        minimal.starts_with("sha256:") && minimal.ends_with('\n') && minimal.lines().count() == 1,
        "{minimal:?}"
    );
    assert_eq!(minimal, digest("pass-reordered.yaml"));
    assert_ne!(minimal, digest("pass-references.yaml"));
}

/// The acceptance of story `slice-fixture`: the b10x fixture, an ecosystem file and the six system
/// files it names, validates with exit 0 and no finding. The command reads local files only.
#[test]
fn validate_exits_0_on_the_b10x_fixture() {
    let path = fixtures().join("../b10x/ecosystem.yaml");
    let output = topospec(&["validate", "--spec", path.to_str().unwrap(), "--digest"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("sha256:"), "{stdout}");
}

#[test]
fn validate_without_spec_exits_2_with_usage() {
    for args in [
        &["validate"][..],
        &["validate", "--spec"],
        &["validate", "--bogus"],
    ] {
        let output = topospec(args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(
            stderr.contains("usage: topospec validate --spec <file> [--digest]"),
            "{args:?}: {stderr}"
        );
    }
}

#[test]
fn an_unreadable_spec_exits_2() {
    let path = fixtures().join("no-such-file.yaml");
    let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("cannot read"), "{stderr}");
}

/// Design § 22 R11: a file over 16 MiB is refused with TS-INPUT-SIZE and exit 2. The file is
/// built here, not committed (the core test `each_generated_code_names_a_test_that_exists`).
#[test]
fn an_input_over_16_mib_is_ts_input_size() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("over-16-mib.yaml");
    let mut text = std::fs::read_to_string(fixtures().join("pass-minimal.yaml")).expect("reads");
    text.push('#');
    text.push_str(&"x".repeat(16 * 1024 * 1024 + 1 - text.len()));
    std::fs::write(&path, &text).expect("writes");
    let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
    std::fs::remove_file(&path).expect("removes");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert_eq!(
        stderr,
        "TS-INPUT-SIZE $: the input is over 16777216 bytes (16 MiB)\n"
    );
}

/// Design § 12.2: findings that cannot be written are an operational failure, exit 4, not a
/// panic.
#[test]
fn findings_that_cannot_be_written_exit_4() {
    let spec = fixtures().join("fail-TS002.yaml");
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(["validate", "--spec", spec.to_str().unwrap()])
        .stderr(std::process::Stdio::from(full))
        .output()
        .expect("run topospec");
    assert_eq!(output.status.code(), Some(4));
}

/// The digest half of the same rule: stdout refuses the write, the command says so and exits 4.
#[test]
fn a_digest_that_cannot_be_written_exits_4() {
    let spec = fixtures().join("pass-minimal.yaml");
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(["validate", "--spec", spec.to_str().unwrap(), "--digest"])
        .stdout(std::process::Stdio::from(full))
        .output()
        .expect("run topospec");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(4), "{stderr}");
    assert!(stderr.contains("cannot write"), "{stderr}");
}

/// Design § 22 R28 (7): when the thread of the tag pass cannot be started, the loader runs the
/// tag pass after the first parser on its own thread and does not panic. A stack of 2^62 bytes
/// for each new thread (`RUST_MIN_STACK`) makes every thread start fail; the command still
/// accepts a valid file, still refuses a tag and still puts a YAML error first.
#[test]
fn a_thread_that_cannot_be_started_runs_the_tag_pass_in_place() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-thread");
    std::fs::create_dir_all(&dir).expect("scratch directory");
    let tagged = dir.join("tagged.yaml");
    std::fs::write(
        &tagged,
        "schema: topospec/0.1\necosystem: {id: !!str demo}\nsystems: []\n",
    )
    .expect("write");
    let run = |spec: &PathBuf| {
        Command::new(env!("CARGO_BIN_EXE_topospec"))
            .args(["validate", "--spec", spec.to_str().unwrap()])
            .env("RUST_MIN_STACK", (1u64 << 62).to_string())
            .output()
            .expect("run topospec")
    };
    let output = run(&fixtures().join("pass-references.yaml"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let output = run(&tagged);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.starts_with("TS-YAML $: a YAML tag (tag:yaml.org,2002:str) at line 2"),
        "{stderr}"
    );
    let output = run(&fixtures().join("fail-TS-YAML.yaml"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.starts_with("TS-YAML $: ") && !stderr.contains("a YAML tag"),
        "{stderr}"
    );
}
