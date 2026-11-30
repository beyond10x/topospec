//! Tests of `topospec_core::resolve`: unique IDs (TS001), references that resolve (TS002),
//! aliases without ambiguity or cycles, and IDs a MetaSpec link id can carry (TS-ID-CHARS).

use std::path::Path;

use topospec_core::load::load_str;
use topospec_core::model::Diagnostic;
use topospec_core::resolve::{Resolved, resolve};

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
    capabilities:
      - {id: demo:alpha/parse, context: parsing}
    contracts:
      - {id: demo:alpha/api, kind: package_api, stability: stable, reference: alpha@1}
  - id: demo:beta
    kind: tool
    domain: engineering
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Check the nouns
";

/// `HEAD` followed by `tail`, loaded and resolved.
fn run(tail: &str) -> Result<Resolved, Vec<String>> {
    let text = format!("{HEAD}{tail}");
    let topology = load_str(&text).unwrap_or_else(|d| panic!("does not load: {d:?}\n{text}"));
    resolve(&topology).map_err(|d| d.iter().map(Diagnostic::to_string).collect())
}

fn refused(tail: &str) -> Vec<String> {
    match run(tail) {
        Ok(_) => panic!("resolves:\n{HEAD}{tail}"),
        Err(lines) => lines,
    }
}

/// A `relationships:` list of one edge `demo:r` from `demo:beta` to `{kind, id}`.
fn edge_to(kind: &str, id: &str) -> String {
    format!(
        "relationships:\n  - id: demo:r\n    type: uses_contract\n    source: {{kind: system, id: demo:beta}}\n    target: {{kind: {kind}, id: '{id}'}}\n"
    )
}

#[test]
fn every_pass_fixture_resolves() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/validate");
    let mut seen = 0;
    for entry in std::fs::read_dir(&dir).expect("fixtures/validate/") {
        let path = entry.expect("entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !name.starts_with("pass-") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("reads");
        let topology = load_str(&text).unwrap_or_else(|d| panic!("{name}: {d:?}"));
        resolve(&topology).unwrap_or_else(|d| panic!("{name}: {d:?}"));
        seen += 1;
    }
    assert!(seen >= 3, "only {seen} pass fixtures");
}

#[test]
fn declared_endpoints_of_each_kind_resolve() {
    for (kind, id) in [
        ("system", "demo:alpha"),
        ("capability", "demo:alpha/parse"),
        ("contract", "demo:alpha/api"),
    ] {
        run(&edge_to(kind, id)).unwrap_or_else(|d| panic!("{kind} {id}: {d:?}"));
    }
}

#[test]
fn endpoints_another_specification_owns_are_not_resolved() {
    for kind in ["authority", "infrastructure", "artifact"] {
        run(&edge_to(kind, "elsewhere:thing")).unwrap_or_else(|d| panic!("{kind}: {d:?}"));
    }
}

#[test]
fn an_undeclared_endpoint_is_ts002() {
    assert_eq!(
        refused(&edge_to("system", "demo:missing")),
        ["TS002 $.relationships[demo:r].target: system `demo:missing` is not declared"]
    );
    assert_eq!(
        refused(&edge_to("capability", "demo:alpha")),
        ["TS002 $.relationships[demo:r].target: capability `demo:alpha` is not declared"]
    );
    assert_eq!(
        refused(&edge_to("system", "demo:alpha/api")),
        ["TS002 $.relationships[demo:r].target: system `demo:alpha/api` is not declared"]
    );
    assert_eq!(
        refused(&edge_to("component", "demo:alpha/lexer")),
        [
            "TS002 $.relationships[demo:r].target: component `demo:alpha/lexer` is not declared; topospec/0.1 declares no components"
        ]
    );
}

#[test]
fn a_duplicate_system_id_is_ts001() {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/validate/fail-TS001.yaml"),
    )
    .expect("reads");
    let diagnostics = resolve(&load_str(&text).expect("loads")).expect_err("refused");
    let lines: Vec<String> = diagnostics.iter().map(Diagnostic::to_string).collect();
    assert_eq!(
        lines,
        ["TS001 $.systems[demo:alpha]: ID `demo:alpha` is declared 2 times"]
    );
}

#[test]
fn ids_share_one_namespace_across_kinds() {
    let tail = "    bindings:\n      - {id: demo:alpha, kind: repository, locator: https://example.org/b}\n";
    assert_eq!(
        refused(tail),
        ["TS001 $.systems[demo:alpha]: ID `demo:alpha` is declared 2 times"]
    );
    let tail = "    capabilities:\n      - {id: demo:alpha/parse, context: parsing}\n";
    assert_eq!(
        refused(tail),
        [
            "TS001 $.systems[demo:alpha].capabilities[demo:alpha/parse]: ID `demo:alpha/parse` is declared 2 times"
        ]
    );
}

#[test]
fn an_alias_chain_resolves_to_its_system() {
    let tail = format!(
        "aliases:\n  - {{name: old, target: demo:alpha}}\n  - {{name: older, target: old}}\n{}",
        edge_to("system", "older")
    );
    let resolved = run(&tail).expect("resolves");
    assert_eq!(resolved.aliases["older"], "demo:alpha");
    assert_eq!(resolved.aliases["old"], "demo:alpha");
}

#[test]
fn an_alias_declared_twice_is_ambiguous() {
    assert_eq!(
        refused(
            "aliases:\n  - {name: core, target: demo:beta}\n  - {name: core, target: demo:alpha}\n"
        ),
        ["TS-ALIAS-AMBIGUOUS $.aliases[core]: alias `core` names 2 targets: demo:alpha, demo:beta"]
    );
}

#[test]
fn an_alias_that_is_a_declared_id_is_ambiguous() {
    assert_eq!(
        refused("aliases:\n  - {name: demo:alpha, target: demo:beta}\n"),
        ["TS-ALIAS-AMBIGUOUS $.aliases[demo:alpha]: alias `demo:alpha` is also a declared ID"]
    );
}

#[test]
fn a_reference_through_an_ambiguous_alias_is_reported_once() {
    let tail = format!(
        "aliases:\n  - {{name: core, target: demo:beta}}\n  - {{name: core, target: demo:alpha}}\n{}",
        edge_to("system", "core")
    );
    let lines = refused(&tail);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("TS-ALIAS-AMBIGUOUS "), "{lines:?}");
}

#[test]
fn an_alias_cycle_is_reported_once() {
    let tail = format!(
        "aliases:\n  - {{name: c, target: a}}\n  - {{name: b, target: c}}\n  - {{name: a, target: b}}\n  - {{name: tail, target: b}}\n{}",
        edge_to("system", "tail")
    );
    assert_eq!(
        refused(&tail),
        ["TS-ALIAS-CYCLE $.aliases[a]: alias chain returns to its start: a, b, c, a"]
    );
    assert_eq!(
        refused("aliases:\n  - {name: self, target: self}\n"),
        ["TS-ALIAS-CYCLE $.aliases[self]: alias chain returns to its start: self, self"]
    );
}

#[test]
fn an_alias_to_nothing_is_ts002() {
    assert_eq!(
        refused("aliases:\n  - {name: old, target: demo:gone}\n"),
        ["TS002 $.aliases[old].target: `demo:gone` is neither a system nor an alias"]
    );
    assert_eq!(
        refused("aliases:\n  - {name: old, target: demo:alpha/api}\n"),
        ["TS002 $.aliases[old].target: `demo:alpha/api` is neither a system nor an alias"]
    );
}

#[test]
fn an_id_holding_a_link_separator_is_ts_id_chars() {
    for bad in ["->", "#", "?"] {
        let id = format!("demo:x{bad}y");
        let tail = format!(
            "aliases:\n  - {{name: 'a{bad}b', target: demo:alpha}}\n{}",
            edge_to("authority", &id)
        );
        assert_eq!(
            refused(&tail),
            [
                format!("TS-ID-CHARS $.aliases[a{bad}b].name: ID `a{bad}b` {ID_RULE}"),
                format!("TS-ID-CHARS $.relationships[demo:r].target.id: ID `{id}` {ID_RULE}"),
            ]
        );
    }
}

/// The message of TS-ID-CHARS after the quoted ID (design § 22 R11).
const ID_RULE: &str =
    "is not an ID: an ASCII letter or digit, then ASCII letters, digits, `.`, `_`, `:`, `/` or `-`";

/// One allowed character set, ASCII only (design § 22 R11): a line break, a space, a
/// Unicode-normalization twin and a leading punctuation mark or slash are all TS-ID-CHARS; a `/`
/// inside an ID is allowed, as in the design's `b10x:substrate/confined-execution` (§ 6.2, § 8).
#[test]
fn an_id_outside_the_id_characters_is_ts_id_chars() {
    for (yaml, shown) in [
        ("'demo:x y'", "demo:x y"),
        ("'demo:x '", "demo:x "),
        ("\"demo:x\\ny\"", "demo:x\\ny"),
        ("\"demo:x\\ty\"", "demo:x\\ty"),
        ("d\u{e9}mo:x", "d\u{e9}mo:x"),
        ("de\u{301}mo:x", "de\u{301}mo:x"),
        ("'/demo'", "/demo"),
        ("'-demo:x'", "-demo:x"),
        ("'.demo'", ".demo"),
        ("'demo:x\u{ff1a}y'", "demo:x\u{ff1a}y"),
    ] {
        assert_eq!(
            refused(&edge_to("authority", "").replace("id: ''", &format!("id: {yaml}"))),
            [format!(
                "TS-ID-CHARS $.relationships[demo:r].target.id: ID `{shown}` {ID_RULE}"
            )],
            "{yaml}"
        );
    }
    for good in [
        "A",
        "9",
        "a.b_c:d-e",
        "Demo:X9",
        "b10x:substrate/confined-execution",
    ] {
        run(&edge_to("authority", good)).unwrap_or_else(|d| panic!("{good}: {d:?}"));
    }
}

#[test]
fn every_id_field_is_checked_for_link_separators() {
    let text = "schema: topospec/0.1
ecosystem:
  id: e#
systems:
  - id: s#
    kind: library
    domain: d#
    lifecycle: experimental
    owner: o#
    purpose: p#
    bindings: [{id: b#, kind: package, locator: l#}]
    capabilities: [{id: c#, context: x#}]
    contracts: [{id: k#, kind: cli, stability: stable, reference: r#}]
aliases: [{name: a#, target: s#}]
relationships:
  - {id: r#, type: realizes, source: {kind: system, id: a#}, target: {kind: contract, id: k#}}
";
    let diagnostics = resolve(&load_str(text).expect("loads")).expect_err("refused");
    let mut paths: Vec<String> = diagnostics
        .iter()
        .map(|d| format!("{} {}", d.code, d.path))
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            "TS-ID-CHARS $.aliases[a#].name",
            "TS-ID-CHARS $.aliases[a#].target",
            "TS-ID-CHARS $.ecosystem.id",
            "TS-ID-CHARS $.relationships[r#].id",
            "TS-ID-CHARS $.relationships[r#].source.id",
            "TS-ID-CHARS $.relationships[r#].target.id",
            "TS-ID-CHARS $.systems[s#].bindings[b#].id",
            "TS-ID-CHARS $.systems[s#].capabilities[c#].id",
            "TS-ID-CHARS $.systems[s#].contracts[k#].id",
            "TS-ID-CHARS $.systems[s#].domain",
            "TS-ID-CHARS $.systems[s#].id",
            "TS-ID-CHARS $.systems[s#].owner",
        ]
    );
}

#[test]
fn resolve_diagnostics_come_out_sorted() {
    let tail = format!(
        "aliases:\n  - {{name: z, target: nowhere}}\n  - {{name: a, target: gone}}\n{}",
        edge_to("system", "demo:missing")
    );
    let lines = refused(&tail);
    let mut sorted = lines.clone();
    sorted.sort();
    assert_eq!(lines, sorted);
    assert_eq!(lines.len(), 3, "{lines:?}");
}

/// `HEAD`'s ecosystem `demo` with one more system, `id`, declared after `demo:beta`.
fn with_system(id: &str) -> String {
    format!(
        "  - id: '{id}'\n    kind: tool\n    domain: engineering\n    lifecycle: experimental\n    owner: demo:maintainers\n    purpose: Check the qualifier\n"
    )
}

/// Design § 22 R14 (1) and (10): an ecosystem's systems are the systems its ID qualifies, and
/// the ESS `SystemId` cannot state the qualifier of one ecosystem, so the resolver requires it:
/// a declared system's ID starts with `<ecosystem id>:` and something after it (TS-QUALIFIER).
#[test]
fn a_declared_system_id_carries_the_qualifier_of_its_ecosystem() {
    for bad in [
        "gamma",
        "other:gamma",
        "demox:gamma",
        "demo/gamma",
        "demo:",
        "Demo:gamma",
    ] {
        let lines = refused(&with_system(bad));
        assert_eq!(
            lines,
            [format!(
                "TS-QUALIFIER $.systems[{bad}].id: system ID `{bad}` does not start with `demo:`, the qualifier of the ecosystem that declares it"
            )],
            "{bad}"
        );
    }
    for good in ["demo:gamma", "demo:gamma/sub", "demo::gamma"] {
        run(&with_system(good)).unwrap_or_else(|d| panic!("{good}: {d:?}"));
    }
}

/// The qualifier is required of a declaration, not of a reference: an endpoint naming a system
/// of another ecosystem is a reference, which is TS002 when nothing declares it and never
/// TS-QUALIFIER.
#[test]
fn a_reference_to_a_system_of_another_ecosystem_is_no_qualifier_finding() {
    let lines = refused(&edge_to("system", "other:gamma"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("TS002 "), "{lines:?}");
    run(&edge_to("authority", "other:board")).expect("an authority of another ecosystem resolves");
}

/// An ID outside the ID characters is TS-ID-CHARS only, not also TS-QUALIFIER.
#[test]
fn an_id_outside_the_id_characters_is_no_qualifier_finding() {
    let lines = refused(&with_system("gamma#1"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("TS-ID-CHARS "), "{lines:?}");
}
