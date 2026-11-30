//! Adversarial cases for `topospec_core::load` and `topospec_core::resolve`, held against
//! `docs/format.md`: each finding is one line `<code> <path>: <message>`, a value of the wrong
//! type is `TS-SCHEMA`, and keys are compared as YAML values.

use topospec_core::load::load_str;
use topospec_core::model::Diagnostic;
use topospec_core::resolve::resolve;

const HEAD: &str = "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - id: demo:alpha
    kind: library
    domain: systems
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Read the nouns
";

/// The rendered diagnostics of `text`, from the loader or else the resolver; `text` must be
/// refused by one of them.
fn findings(text: &str) -> Vec<String> {
    let diagnostics = match load_str(text) {
        Err(diagnostics) => diagnostics,
        Ok(topology) => match resolve(&topology) {
            Err(diagnostics) => diagnostics,
            Ok(_) => panic!("accepted:\n{text}"),
        },
    };
    diagnostics.iter().map(Diagnostic::to_string).collect()
}

/// docs/format.md § Diagnostics: "Each finding is one line on stderr". A key the author wrote
/// with a line break must not split a finding into two lines, or forge a second one.
#[test]
fn a_key_holding_a_line_break_still_gives_one_line_per_finding() {
    let text = format!("{HEAD}    \"colour\\nTS002 $.forged\": blue\n");
    let lines = findings(&text);
    assert!(!lines.is_empty());
    for line in &lines {
        assert!(
            !line.contains('\n') && !line.contains('\r'),
            "a finding spans more than one line: {line:?}"
        );
    }
}

/// The same for an ID: TS-ID-CHARS quotes the ID it refuses.
#[test]
fn an_id_holding_a_line_break_still_gives_one_line_per_finding() {
    let text = HEAD.replace(
        "  - id: demo:alpha\n",
        "  - id: \"demo:alpha#\\nTS001 $.forged: x\"\n",
    );
    let lines = findings(&text);
    assert!(!lines.is_empty());
    for line in &lines {
        assert!(
            !line.contains('\n') && !line.contains('\r'),
            "a finding spans more than one line: {line:?}"
        );
    }
}

/// docs/format.md: TS-YAML is text that is not one YAML document or holds a tag; a wrong type is
/// TS-SCHEMA. An integer above u64::MAX is valid YAML of the wrong type.
#[test]
fn an_integer_above_u64_is_a_wrong_type_not_ts_yaml() {
    let text = HEAD.replace("purpose: Read the nouns", "purpose: 18446744073709551616");
    assert_eq!(
        findings(&text),
        ["TS-SCHEMA $.systems[demo:alpha].purpose: expected a string"]
    );
}

/// `1` (an int) and `1.0` (a float) are two YAML values, so two keys; the loader's own test
/// `keys_are_compared_as_yaml_values` states the rule for `1` and `'1'`.
#[test]
fn an_int_key_and_a_float_key_are_two_keys() {
    let text = format!("{HEAD}1: a\n1.0: b\n");
    let lines = findings(&text);
    assert!(
        !lines.iter().any(|l| l.starts_with("TS-DUPLICATE-KEY")),
        "{lines:?}"
    );
}

/// docs/format.md: "A `null` value counts as absent". No other test holds it: dropping the null
/// filter in the loader leaves the suite green.
#[test]
fn a_null_value_counts_as_absent() {
    let absent = load_str(HEAD).expect("loads");
    let nulls = format!(
        "{}aliases: ~\nrelationships: null\n",
        HEAD.replace(
            "    owner: demo:maintainers\n",
            "    owner: demo:maintainers\n    name: null\n    layer: ~\n    bindings: null\n",
        )
    );
    let nulls = load_str(&nulls).unwrap_or_else(|d| panic!("{d:?}"));
    assert_eq!(absent.digest(), nulls.digest());
}

/// docs/format.md: "Every string is non-empty". A string of spaces is empty to the loader; no
/// other test holds it, so `trim` could be dropped with the suite green.
#[test]
fn a_string_of_spaces_is_empty() {
    let text = HEAD.replace("purpose: Read the nouns", "purpose: \x27   \x27");
    assert_eq!(
        findings(&text),
        ["TS-SCHEMA $.systems[demo:alpha].purpose: must not be empty"]
    );
}

/// A UTF-8 byte order mark before the first line, as some editors write it, is allowed by YAML
/// (§ 5.2 of YAML 1.2) and is not a second document. The file is the same topology.
#[test]
fn a_byte_order_mark_is_not_a_second_document() {
    let plain = load_str(HEAD).expect("loads");
    let marked = load_str(&format!("\u{feff}{HEAD}")).unwrap_or_else(|d| panic!("{d:?}"));
    assert_eq!(plain.digest(), marked.digest());
}

/// docs/format.md: TS-YAML is text that "holds a YAML tag". `!!binary` is a tag, and the loader
/// reads its base64 text as the ID itself instead of refusing it.
#[test]
fn a_binary_tag_is_ts_yaml() {
    let text = HEAD.replace("  - id: demo:alpha\n", "  - id: !!binary ZGVtbw==\n");
    let lines = findings(&text);
    assert!(
        lines.len() == 1 && lines[0].starts_with("TS-YAML $"),
        "{lines:?}"
    );
}
