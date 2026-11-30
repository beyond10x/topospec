//! Adversarial cases of `topospec_core::project` (story `graph-projection`): ends of other
//! specifications that share the ID of a part.

use topospec_core::graph::{LocalPredicates, build_cycles};
use topospec_core::load::load_str;
use topospec_core::model::EndpointKind;
use topospec_core::project::{GraphDocument, derived_link_ids};
use topospec_core::resolve::{Resolved, resolve};

fn resolved(text: &str) -> Resolved {
    let topology = load_str(text).unwrap_or_else(|d| panic!("does not load: {d:?}\n{text}"));
    resolve(&topology).unwrap_or_else(|d| panic!("does not resolve: {d:?}\n{text}"))
}

fn system(id: &str, purpose: &str) -> String {
    let purpose = serde_json::to_string(purpose).expect("JSON string");
    format!(
        "  - id: {id}\n    kind: library\n    domain: systems\n    lifecycle: experimental\n    owner: demo:maintainers\n    purpose: {purpose}\n"
    )
}

/// An `artifact`, `infrastructure` or `authority` end belongs to another specification: `docs/graph.md`
/// says an artifact `demo:alpha` is not the system `demo:alpha`, TS003 finds no cycle through it,
/// and the MetaSpec owner's answer 4 keeps such an end a ghost end. The projection draws it on the
/// system part of the same ID, so MetaSpec shows a build self-loop and a two-system build cycle
/// that `topospec validate` accepts.
#[test]
fn an_end_of_another_specification_is_no_part_even_when_a_part_has_its_id() {
    let text = format!(
        "schema: topospec/0.1\necosystem:\n  id: demo\nsystems:\n{}{}relationships:\n  - id: demo:alpha-builds-on-its-artifact\n    type: build_depends_on\n    source: {{kind: system, id: demo:alpha}}\n    target: {{kind: artifact, id: demo:alpha}}\n  - id: demo:alpha-on-infra\n    type: build_depends_on\n    source: {{kind: system, id: demo:alpha}}\n    target: {{kind: infrastructure, id: demo:beta}}\n  - id: demo:beta-on-alpha\n    type: build_depends_on\n    source: {{kind: system, id: demo:beta}}\n    target: {{kind: system, id: demo:alpha}}\n",
        system("demo:alpha", "Hold a node"),
        system("demo:beta", "Hold another node")
    );
    let resolved = resolved(&text);
    assert!(
        build_cycles(&resolved, &LocalPredicates).is_empty(),
        "TS003 finds no cycle here"
    );
    let document = GraphDocument::project(&resolved, "demo.yaml");
    let outside = |kind: EndpointKind| {
        matches!(
            kind,
            EndpointKind::Authority | EndpointKind::Infrastructure | EndpointKind::Artifact
        )
    };
    let mut drawn_on_a_part = Vec::new();
    for r in &resolved.topology.relationships {
        let link = document
            .links
            .iter()
            .find(|l| l.relationship == r.id)
            .expect("one link per relationship");
        for (kind, end) in [(r.source.kind, &link.from), (r.target.kind, &link.to)] {
            if outside(kind) && document.parts.contains_key(end) {
                drawn_on_a_part.push(format!("{}: {kind} end drawn on part {end}", r.id));
            }
        }
    }
    assert_eq!(
        drawn_on_a_part,
        Vec::<String>::new(),
        "links: {:?}",
        derived_link_ids(&document.links)
    );
}
