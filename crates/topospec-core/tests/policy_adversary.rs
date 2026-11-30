//! Adversarial cases of `topospec_core::policy` (story `boundary-policies`): the cost of the
//! TS005 evaluation against the resource bound of design § 16.

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use topospec_core::graph::LocalPredicates;
use topospec_core::load::load_str;
use topospec_core::policy::evaluate;
use topospec_core::resolve::{Resolved, resolve};

fn resolved(text: &str) -> Resolved {
    let topology = load_str(text).unwrap_or_else(|d| panic!("does not load: {d:?}"));
    resolve(&topology).unwrap_or_else(|d| panic!("does not resolve: {d:?}"))
}

/// `count` primitives systems, each building on the next: one chain, no cycle.
fn chain(count: usize) -> String {
    let mut text = String::from("schema: topospec/0.1\necosystem:\n  id: demo\nsystems:\n");
    for i in 0..count {
        text.push_str(&format!(
            "  - {{id: demo:s{i:04}, kind: library, domain: systems, layer: primitives, lifecycle: experimental, owner: demo:o, purpose: Link}}\n"
        ));
    }
    text.push_str("relationships:\n");
    for i in 0..count - 1 {
        text.push_str(&format!(
            "  - {{id: demo:e{i:04}, type: build_depends_on, source: {{kind: system, id: demo:s{i:04}}}, target: {{kind: system, id: demo:s{:04}}}}}\n",
            i + 1
        ));
    }
    text.push_str(
        "policies:
  - id: demo:foundation
    select: {source_layers: [primitives], edge_types: [build_depends_on]}
    assert: {reachable_layers: [semantics, primitives]}
    severity: error
    mode: report
    explanation: Foundations reach no consumer.
",
    );
    text
}

/// Design § 16: "validate a graph of 1,000 systems and 20,000 edges in under five seconds" and
/// "bound ... policy evaluation resources". A chain of 1,000 primitives systems has 999 edges and
/// meets its foundation policy: no finding. `evaluate` asks `GraphPredicates::reachable` for every
/// selected system and gets a witness path for every node reached, also the nodes that are no
/// finding, so a chain costs about n^3 / 6 path elements (1.7e8 strings at 1,000 systems) before
/// a single finding is formed. The run is bounded at the § 16 five seconds and the test does not
/// wait longer.
#[test]
fn ts005_over_a_chain_of_1000_systems_with_no_finding_ends_within_the_design_bound() {
    let resolved = resolved(&chain(1000));
    let (send, receive) = mpsc::channel();
    let started = Instant::now();
    thread::spawn(move || {
        let findings = evaluate(&resolved, &LocalPredicates);
        let _ = send.send(findings.len());
    });
    match receive.recv_timeout(Duration::from_secs(5)) {
        Ok(found) => {
            assert_eq!(found, 0, "the chain meets its policy");
            eprintln!("evaluate: {:?}", started.elapsed());
        }
        Err(_) => panic!(
            "evaluate of one TS005 policy over a chain of 1,000 systems with no finding ran over 5 s (design § 16)"
        ),
    }
}
