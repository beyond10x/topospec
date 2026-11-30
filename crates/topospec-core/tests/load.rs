//! Tests of `topospec_core::load`: the authored form (`docs/format.md`) is read into the model
//! in canonical order, refused with sorted diagnostics, and hashed to one digest whatever the
//! order of its lists and keys.

use std::path::{Path, PathBuf};

use proptest::prelude::*;
use topospec_core::load::{MAX_INPUT_BYTES, load_bytes, load_str};
use topospec_core::model::{Code, Diagnostic};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/validate")
}

fn fixture(name: &str) -> String {
    let path = fixtures().join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} reads: {e}", path.display()))
}

/// The rendered diagnostics of `text`, which must be refused.
fn refused(text: &str) -> Vec<String> {
    match load_str(text) {
        Ok(topology) => panic!("accepted: {topology:?}\n{text}"),
        Err(diagnostics) => diagnostics.iter().map(Diagnostic::to_string).collect(),
    }
}

const HEAD: &str = "schema: topospec/0.1\necosystem:\n  id: demo\n";

const SYSTEM: &str = "  - id: demo:alpha
    kind: library
    domain: systems
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Read the nouns
";

/// A document of `HEAD`, one system `demo:alpha` with `extra` lines appended to it, and `tail`.
fn document(extra: &str, tail: &str) -> String {
    format!("{HEAD}systems:\n{SYSTEM}{extra}{tail}")
}

#[test]
fn reordered_input_same_digest() {
    let minimal = load_str(&fixture("pass-minimal.yaml")).expect("pass-minimal.yaml loads");
    let reordered = load_str(&fixture("pass-reordered.yaml")).expect("pass-reordered.yaml loads");
    assert_eq!(minimal, reordered, "one topology, two orders, two models");
    assert_eq!(minimal.digest(), reordered.digest());
}

#[test]
fn the_digest_is_sha256_of_the_canonical_form() {
    let topology = load_str(&fixture("pass-minimal.yaml")).expect("loads");
    let digest = topology.digest();
    let hex = digest.strip_prefix("sha256:").expect("sha256: prefix");
    assert_eq!(hex.len(), 64, "{digest}");
    assert!(
        hex.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "{digest}"
    );
    let json = topology.canonical_json();
    assert!(!json.contains('\n'), "{json}");
    assert!(json.starts_with(r#"{"aliases":[],"ecosystem":{"id":"demo","name":"Demo"},"#));
}

#[test]
fn a_changed_value_changes_the_digest() {
    let base = load_str(&document("", "")).expect("loads");
    let changed = load_str(&document("", "").replace("Read the nouns", "Read nouns")).unwrap();
    assert_ne!(base.digest(), changed.digest());
}

#[test]
fn an_absent_list_and_an_empty_list_are_one_topology() {
    let absent = load_str(&document("", "")).expect("loads");
    let empty = load_str(&document(
        "    bindings: []\n",
        "aliases: []\nrelationships: []\n",
    ))
    .expect("loads");
    assert_eq!(absent.digest(), empty.digest());
}

#[test]
fn a_duplicate_key_is_named_with_its_path() {
    let text = document("    owner: demo:other\n", "");
    assert_eq!(
        refused(&text),
        ["TS-DUPLICATE-KEY $.systems[demo:alpha]: key `owner` is given 2 times"]
    );
    let top = format!("{HEAD}ecosystem:\n  id: other\nsystems: []\n");
    assert_eq!(
        refused(&top),
        ["TS-DUPLICATE-KEY $: key `ecosystem` is given 2 times"]
    );
}

#[test]
fn a_duplicate_key_in_a_flow_mapping_is_found() {
    let text = document(
        "",
        "relationships:\n  - id: demo:r\n    type: realizes\n    source: {kind: system, kind: system, id: demo:alpha}\n    target: {kind: system, id: demo:alpha}\n",
    );
    assert_eq!(
        refused(&text),
        ["TS-DUPLICATE-KEY $.relationships[demo:r].source: key `kind` is given 2 times"]
    );
}

#[test]
fn text_that_is_not_yaml_is_ts_yaml() {
    let lines = refused(&fixture("fail-TS-YAML.yaml"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("TS-YAML $: "), "{lines:?}");
}

#[test]
fn the_schema_version_is_required_and_must_be_known() {
    assert_eq!(
        refused(&fixture("fail-TS-SCHEMA.yaml")),
        [
            "TS-SCHEMA $.schema: unsupported schema `topospec/9.9`; this release reads `topospec/0.1`"
        ]
    );
    let missing = document("", "").replace("schema: topospec/0.1\n", "");
    assert_eq!(
        refused(&missing),
        ["TS-SCHEMA $.schema: required field is missing"]
    );
    assert_eq!(refused("- a\n- b\n"), ["TS-SCHEMA $: expected a mapping"]);
}

/// Without the known schema the format is unknown, so the schema finding is the only one.
#[test]
fn a_missing_or_unknown_schema_is_the_only_finding() {
    let text = document("    colour: blue\n", "extra: 1\n");
    assert_eq!(
        refused(&text.replace("schema: topospec/0.1\n", "")),
        ["TS-SCHEMA $.schema: required field is missing"]
    );
    assert_eq!(
        refused(&text.replace("topospec/0.1", "topospec/0.2")),
        [
            "TS-SCHEMA $.schema: unsupported schema `topospec/0.2`; this release reads `topospec/0.1`"
        ]
    );
    assert_eq!(
        refused(&text.replace("schema: topospec/0.1", "schema: 1")),
        ["TS-SCHEMA $.schema: expected a string"]
    );
}

/// A number key and a string key with the same digits are two keys, not a duplicate.
#[test]
fn keys_are_compared_as_yaml_values() {
    let text = document("", "1: a\n'1': b\n");
    assert_eq!(
        refused(&text),
        [
            "TS-SCHEMA $: key `1` is not a string",
            "TS-SCHEMA $.1: unknown field"
        ]
    );
}

#[test]
fn an_unknown_field_is_ts_schema() {
    let text = document("    colour: blue\n", "extra: 1\n");
    assert_eq!(
        refused(&text),
        [
            "TS-SCHEMA $.extra: unknown field",
            "TS-SCHEMA $.systems[demo:alpha].colour: unknown field",
        ]
    );
}

#[test]
fn a_value_outside_a_closed_set_is_ts_schema() {
    let text = document("", "").replace("kind: library", "kind: framework");
    let lines = refused(&text);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with(
            "TS-SCHEMA $.systems[demo:alpha].kind: `framework` is not one of: specification, library,"
        ),
        "{lines:?}"
    );
    let edge = document(
        "",
        "relationships:\n  - id: demo:r\n    type: depends_on\n    source: {kind: module, id: demo:alpha}\n    target: {kind: system, id: demo:alpha}\n",
    );
    let lines = refused(&edge);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with(
            "TS-SCHEMA $.relationships[demo:r].source.kind: `module` is not one of: system,"
        ),
        "{lines:?}"
    );
    assert!(
        lines[1].starts_with(
            "TS-SCHEMA $.relationships[demo:r].type: `depends_on` is not one of: build_depends_on,"
        ),
        "{lines:?}"
    );
}

#[test]
fn a_missing_field_a_wrong_type_and_an_empty_string_are_ts_schema() {
    let text = document("", "")
        .replace("    owner: demo:maintainers\n", "")
        .replace("domain: systems", "domain: 7")
        .replace("purpose: Read the nouns", "purpose: ''");
    assert_eq!(
        refused(&text),
        [
            "TS-SCHEMA $.systems[demo:alpha].domain: expected a string",
            "TS-SCHEMA $.systems[demo:alpha].owner: required field is missing",
            "TS-SCHEMA $.systems[demo:alpha].purpose: must not be empty",
        ]
    );
}

#[test]
fn a_list_item_without_an_id_is_named_by_its_index() {
    let text = format!("{HEAD}systems:\n{SYSTEM}  - kind: tool\n");
    let lines = refused(&text);
    assert!(
        lines.contains(&"TS-SCHEMA $.systems[1].id: required field is missing".to_string()),
        "{lines:?}"
    );
}

#[test]
fn diagnostics_come_out_sorted() {
    let text = document("    zeta: 1\n    alpha: 1\n", "omega: 1\n");
    let lines = refused(&text);
    let mut sorted = lines.clone();
    sorted.sort();
    assert_eq!(lines, sorted);
    assert_eq!(lines.len(), 3, "{lines:?}");
}

/// Every code the crate can emit has its `fail-<code>.yaml`, and every `fail-*.yaml` names a code.
/// A code in `GENERATED` has no committed file: its input is too large to commit, and the test
/// named beside it builds that input instead.
#[test]
fn every_code_has_a_fail_fixture_and_every_fail_fixture_a_code() {
    let mut names: Vec<String> = std::fs::read_dir(fixtures())
        .expect("fixtures/validate/ exists")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for code in Code::ALL
        .iter()
        .filter(|c| !GENERATED.iter().any(|(g, _)| g == *c))
    {
        let name = format!("fail-{code}.yaml");
        assert!(names.contains(&name), "no fixture {name}");
    }
    for name in &names {
        if let Some(code) = name
            .strip_prefix("fail-")
            .and_then(|n| n.strip_suffix(".yaml"))
        {
            assert!(
                Code::from_wire(code).is_some(),
                "{name} names no code the crate emits"
            );
        } else {
            assert!(
                name.starts_with("pass-") && name.ends_with(".yaml"),
                "{name} is neither pass-<name>.yaml nor fail-<code>.yaml"
            );
        }
    }
}

/// The codes whose failing input is built by a test rather than committed, each with that test
/// (in this file, or in the CLI's `tests/load.rs` for the command-line half).
const GENERATED: &[(Code, &str)] = &[(Code::InputSize, "an_input_over_16_mib_is_ts_input_size")];

#[test]
fn each_generated_code_names_a_test_that_exists() {
    let source = include_str!("load.rs");
    for (code, test) in GENERATED {
        assert!(
            source.contains(&format!("fn {test}()")),
            "{code}: no test {test} builds its input"
        );
        assert!(
            !fixtures().join(format!("fail-{code}.yaml")).exists(),
            "{code} is both generated and committed"
        );
    }
}

/// Design § 22 R11: an input over 16 MiB is refused before it is parsed.
#[test]
fn an_input_over_16_mib_is_ts_input_size() {
    assert_eq!(MAX_INPUT_BYTES, 16 * 1024 * 1024);
    let base = document("", "");
    let mut at_limit = base.clone();
    at_limit.push('#');
    at_limit.push_str(&"x".repeat(MAX_INPUT_BYTES - at_limit.len()));
    assert_eq!(at_limit.len(), MAX_INPUT_BYTES);
    assert_eq!(
        load_str(&at_limit).expect("16 MiB loads").digest(),
        load_str(&base).expect("loads").digest()
    );
    let over = format!("{at_limit}x");
    let expected = [format!(
        "TS-INPUT-SIZE $: the input is over {MAX_INPUT_BYTES} bytes (16 MiB)"
    )];
    assert_eq!(refused(&over), expected);
    let lines: Vec<String> = load_bytes(over.as_bytes())
        .expect_err("refused")
        .iter()
        .map(Diagnostic::to_string)
        .collect();
    assert_eq!(lines, expected);
}

/// docs/format.md: "Each finding is one line". Control characters in a path or a message are
/// escaped when a finding is rendered.
#[test]
fn a_rendered_finding_is_always_one_line() {
    let finding = Diagnostic::new(Code::Schema, "$.a\nb", "x\r\u{2028}y\t\u{0}z\u{85}");
    assert_eq!(
        finding.to_string(),
        "TS-SCHEMA $.a\\nb: x\\r\\u{2028}y\\t\\u{0}z\\u{85}"
    );
}

#[test]
fn bytes_that_are_not_utf_8_are_ts_yaml() {
    let mut bytes = document("", "").into_bytes();
    bytes.extend_from_slice(b"# \xff\n");
    let lines: Vec<String> = load_bytes(&bytes)
        .expect_err("refused")
        .iter()
        .map(Diagnostic::to_string)
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("TS-YAML $: the input is not UTF-8"),
        "{lines:?}"
    );
}

#[test]
fn a_byte_order_mark_is_stripped_from_bytes_too() {
    let plain = load_str(&document("", "")).expect("loads");
    let marked = load_bytes(format!("\u{feff}{}", document("", "")).as_bytes()).expect("loads");
    assert_eq!(plain.digest(), marked.digest());
}

/// Any explicit tag is TS-YAML, a core `!!` tag as much as a local `!` one.
#[test]
fn every_tag_is_ts_yaml() {
    for tagged in [
        "!!str demo:alpha",
        "!!binary ZGVtbw==",
        "!local demo:alpha",
        "! demo:alpha",
    ] {
        let text = document("", "").replace("id: demo:alpha", &format!("id: {tagged}"));
        let lines = refused(&text);
        assert!(
            lines.len() == 1 && lines[0].starts_with("TS-YAML $: "),
            "{tagged}: {lines:?}"
        );
    }
    let text = document("    bindings: !!seq []\n", "");
    assert!(refused(&text)[0].starts_with("TS-YAML $: "));
}

/// The core holds no `unsafe` code: its crate root forbids it, and its manifest names no crate
/// that exists to wrap a C library (the tag pass reads a safe-Rust parser).
#[test]
fn the_core_forbids_unsafe_code() {
    let lib = include_str!("../src/lib.rs");
    assert!(
        lib.lines().any(|l| l.trim() == "#![forbid(unsafe_code)]"),
        "src/lib.rs does not forbid unsafe code"
    );
    let manifest = include_str!("../Cargo.toml");
    assert!(
        !manifest.contains("unsafe-libyaml"),
        "topospec-core depends on unsafe-libyaml"
    );
}

/// The systems of a three-system topology, each with its mapping keys in the order given by
/// `order` (a permutation of 0..6) and its bindings in authored order or reversed.
fn shuffled(systems: &[usize], keys: &[usize], reverse_bindings: bool) -> String {
    let mut text = String::from("systems:\n");
    for &n in systems {
        let mut bindings = [
            format!(
                "{{id: demo:s{n}/repository, kind: repository, locator: https://example.org/s{n}}}"
            ),
            format!("{{id: demo:s{n}/package, kind: package, locator: s{n}-core}}"),
        ];
        if reverse_bindings {
            bindings.reverse();
        }
        let fields = [
            format!("id: demo:s{n}"),
            "kind: library".to_string(),
            "domain: systems".to_string(),
            "lifecycle: experimental".to_string(),
            format!("purpose: System {n}"),
            format!("bindings: [{}]", bindings.join(", ")),
        ];
        for (i, &k) in keys.iter().enumerate() {
            text.push_str(if i == 0 { "  - " } else { "    " });
            text.push_str(&fields[k]);
            text.push('\n');
        }
        text.push_str("    owner: demo:maintainers\n");
    }
    text
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    #[test]
    fn reorder_never_changes_the_digest(
        systems in Just(vec![0usize, 1, 2]).prop_shuffle(),
        keys in Just(vec![0usize, 1, 2, 3, 4, 5]).prop_shuffle(),
        reverse in any::<bool>(),
        head_last in any::<bool>(),
    ) {
        let base = format!("{HEAD}{}", shuffled(&[0, 1, 2], &[0, 1, 2, 3, 4, 5], false));
        let body = shuffled(&systems, &keys, reverse);
        let text = if head_last { format!("{body}{HEAD}") } else { format!("{HEAD}{body}") };
        let expected = load_str(&base).expect("base loads").digest();
        let got = load_str(&text).map_err(|d| format!("{d:?}\n{text}")).unwrap().digest();
        prop_assert_eq!(expected, got);
    }
}
