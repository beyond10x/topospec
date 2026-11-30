//! Command-line tests of where `topospec check --projection` finds a projection's source (design
//! § 22 R26, `docs/conformance.md`): for `<dir>/<name>.topospec-graph.yaml` the first of
//! `<dir>/src/<name>.yaml`, `<dir>/ecosystem.yaml` and `<dir>/../ecosystem.yaml` that exists, and
//! a source of another ecosystem refused as the wrong source, distinct from a stale projection.
//! The examples of the pack's class `example` (`fixtures/pack/`) are each checked against their own
//! source this way.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use serde_yaml_ng::Value as Yaml;

fn pack() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pack")
}

fn arg(path: &Path) -> String {
    path.to_string_lossy().into_owned()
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

/// The answer of exit 2, `{"error": <message>}`, as `topospec check --format json` prints it.
fn error_document(message: &str) -> String {
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "error": message }))
        .expect("an error serializes");
    text.push('\n');
    text
}

/// The examples `fixtures/pack/*.topospec-graph.yaml`, by name, in byte order.
fn examples() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(pack())
        .expect("fixtures/pack/")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .filter_map(|name| {
            name.strip_suffix(".topospec-graph.yaml")
                .map(ToString::to_string)
        })
        .collect();
    names.sort();
    names
}

/// The part IDs and derived link IDs of a projection (`docs/projection.md` § Link IDs): a link's
/// text is `<from>-><to>:<carries>`, and the n-th link with one text, from the second on, adds
/// `#<n>`.
fn parts_and_links(projection: &Path) -> BTreeSet<String> {
    let text = std::fs::read_to_string(projection).expect("the projection reads");
    let doc: Yaml = serde_yaml_ng::from_str(&text).expect("the projection parses");
    let mut ids: BTreeSet<String> = doc["parts"]
        .as_mapping()
        .expect("parts")
        .keys()
        .map(|k| k.as_str().expect("a part ID").to_string())
        .collect();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for link in doc["links"].as_sequence().expect("links") {
        let field = |key: &str| link[key].as_str().expect("a link field").to_string();
        let text = format!("{}->{}:{}", field("from"), field("to"), field("carries"));
        let n = seen.entry(text.clone()).or_default();
        *n += 1;
        ids.insert(if *n == 1 { text } else { format!("{text}#{n}") });
    }
    ids
}

/// A fresh directory for one test under the target's temporary directory.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old scratch directory is removed");
    }
    std::fs::create_dir_all(&dir).expect("scratch");
    dir
}

fn copy(from: &Path, to: &Path) {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).expect("the directory is made");
    }
    std::fs::copy(from, to).unwrap_or_else(|e| panic!("{} copies: {e}", from.display()));
}

/// The acceptance of story `example-sources`: every example of the pack's class `example` is
/// checked through `--projection` alone, as MetaSpec runs the tool, and its answer is the answer
/// of its own source `fixtures/pack/src/<name>.yaml`, whose findings name only parts and links of
/// that example's projection.
#[test]
fn each_pack_example_is_checked_against_its_own_source_under_src() {
    let names = examples();
    assert_eq!(names, ["fail-TS003", "fail-TS004", "pass-layers"]);
    for name in names {
        let projection = pack().join(format!("{name}.topospec-graph.yaml"));
        let source = pack().join("src").join(format!("{name}.yaml"));
        let by_projection = topospec(&[
            "check",
            "--format",
            "json",
            "--projection",
            &arg(&projection),
        ]);
        let by_spec = topospec(&["check", "--format", "json", "--spec", &arg(&source)]);
        let code = by_projection.status.code();
        assert!(
            matches!(code, Some(0 | 1 | 3)),
            "{name}: exit {code:?}: {}{}",
            stdout(&by_projection),
            stderr(&by_projection)
        );
        assert_eq!(code, by_spec.status.code(), "{name}");
        assert_eq!(stdout(&by_projection), stdout(&by_spec), "{name}");
        let answer: Value = serde_json::from_str(&stdout(&by_projection)).expect("stdout is JSON");
        let own = parts_and_links(&projection);
        for key in ["violations", "warnings"] {
            for finding in answer[key].as_array().expect("a list") {
                let subject = finding["subject"].as_str().expect("a subject");
                assert!(
                    own.contains(subject),
                    "{name}: {key} names {subject}, not a part or link of its projection"
                );
            }
        }
    }
}

/// A projection checked against the source of another ecosystem is refused with exit 2 as the
/// wrong source, naming the file and both ecosystems, not with the stale-projection text: named
/// by `--spec`, and found by the lookup.
#[test]
fn a_source_of_another_ecosystem_is_refused_as_the_wrong_source() {
    let projection = pack().join("fail-TS003.topospec-graph.yaml");
    let other = pack().join("src/fail-TS004.yaml");
    let message = |source: &Path| {
        format!(
            "the wrong source: the projection is of the ecosystem \"example\", and {} is of the \
             ecosystem \"upward\"",
            source.display()
        )
    };

    let output = topospec(&[
        "check",
        "--format",
        "json",
        "--spec",
        &arg(&other),
        "--projection",
        &arg(&projection),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), error_document(&message(&other)));

    let output = topospec(&[
        "check",
        "--spec",
        &arg(&other),
        "--projection",
        &arg(&projection),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty(), "{}", stdout(&output));
    assert_eq!(
        stderr(&output),
        format!("topospec check: {}\n", message(&other))
    );

    let dir = scratch("projection-source-wrong");
    let copied = dir.join("fail-TS003.topospec-graph.yaml");
    copy(&projection, &copied);
    let found = dir.join("src").join("fail-TS003.yaml");
    copy(&other, &found);
    let output = topospec(&["check", "--format", "json", "--projection", &arg(&copied)]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), error_document(&message(&found)));
}

/// For `<dir>/<name>.topospec-graph.yaml` the candidates are `<dir>/src/<name>.yaml`,
/// `<dir>/ecosystem.yaml` and `<dir>/../ecosystem.yaml`, and the first that exists is the
/// source: each is shown winning by removing the ones before it, each of the later two a source of
/// another ecosystem, so the answer names the one taken. With none of them, the refusal names all
/// three.
#[test]
fn the_source_under_src_comes_before_the_ecosystem_yaml_beside_and_above() {
    let dir = scratch("projection-source-order");
    let here = dir.join("examples");
    let projection = here.join("x.topospec-graph.yaml");
    copy(&pack().join("pass-layers.topospec-graph.yaml"), &projection);
    let under_src = here.join("src").join("x.yaml");
    copy(&pack().join("src/pass-layers.yaml"), &under_src);
    let beside = here.join("ecosystem.yaml");
    copy(&pack().join("src/fail-TS004.yaml"), &beside);
    let above = here.join("..").join("ecosystem.yaml");
    copy(&pack().join("src/fail-TS003.yaml"), &above);
    let run = || {
        topospec(&[
            "check",
            "--format",
            "json",
            "--projection",
            &arg(&projection),
        ])
    };

    let output = run();
    assert_eq!(output.status.code(), Some(3), "{}", stdout(&output));
    let expected = topospec(&["check", "--format", "json", "--spec", &arg(&under_src)]);
    assert_eq!(stdout(&output), stdout(&expected));

    std::fs::remove_file(&under_src).expect("removed");
    let output = run();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stdout(&output),
        error_document(&format!(
            "the wrong source: the projection is of the ecosystem \"layered\", and {} is of the \
             ecosystem \"upward\"",
            beside.display()
        ))
    );

    std::fs::remove_file(&beside).expect("removed");
    let output = run();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stdout(&output),
        error_document(&format!(
            "the wrong source: the projection is of the ecosystem \"layered\", and {} is of the \
             ecosystem \"example\"",
            above.display()
        ))
    );

    std::fs::remove_file(&above).expect("removed");
    let output = run();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stdout(&output),
        error_document(&format!(
            "the projection has no source: none of {}, {} and {} exists, and no --spec",
            under_src.display(),
            beside.display(),
            above.display()
        ))
    );
}

/// A projection not named `<name>.topospec-graph.yaml` has no candidate under `src/`: its source is
/// the `ecosystem.yaml` beside it or above it, as before.
#[test]
fn a_projection_of_another_name_looks_beside_and_above_only() {
    let dir = scratch("projection-source-other-name");
    let projection = dir.join("projection.yaml");
    copy(&pack().join("pass-layers.topospec-graph.yaml"), &projection);
    copy(
        &pack().join("src/pass-layers.yaml"),
        &dir.join("src").join("projection.yaml"),
    );
    let output = topospec(&[
        "check",
        "--format",
        "json",
        "--projection",
        &arg(&projection),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stdout(&output),
        error_document(&format!(
            "the projection has no source: none of {} and {} exists, and no --spec",
            dir.join("ecosystem.yaml").display(),
            dir.join("../ecosystem.yaml").display()
        ))
    );
    copy(
        &pack().join("src/pass-layers.yaml"),
        &dir.join("ecosystem.yaml"),
    );
    let output = topospec(&[
        "check",
        "--format",
        "json",
        "--projection",
        &arg(&projection),
    ]);
    assert_eq!(output.status.code(), Some(3), "{}", stdout(&output));
}
