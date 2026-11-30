//! Adversarial cases for story `github-inventory`: the committed observations against the ESS
//! `Observation` they claim to follow (`spec/5-evidence/observation.yaml`).

use std::path::{Path, PathBuf};

use serde_yaml_ng::Value as Yaml;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// docs/observations.md: "The record follows the `Observation` entity of
/// `spec/5-evidence/observation.yaml`". The entity requires `confidence` (`String`) and
/// `attribution` (`topospec.shared.Attribution`); only `artifact_digest` is `Optional`. The
/// committed b10x observations carry neither required field, so the file is not an instance of
/// the model the specification defines. Specs first: the record changes, or the model does by
/// a recorded decision; a sentence in the format document does neither.
#[test]
fn every_required_field_of_the_ess_observation_is_in_the_committed_observations() {
    let spec: Yaml = serde_yaml_ng::from_str(
        &std::fs::read_to_string(root().join("spec/5-evidence/observation.yaml"))
            .expect("read spec/5-evidence/observation.yaml"),
    )
    .expect("the model parses");
    let entity = spec["entities"]
        .as_sequence()
        .expect("entities")
        .iter()
        .find(|e| e["name"].as_str() == Some("topospec.observation.Observation"))
        .expect("the Observation entity");
    let required: Vec<&str> = entity["fields"]
        .as_sequence()
        .expect("fields")
        .iter()
        .filter(|f| {
            !f["type"]
                .as_str()
                .is_some_and(|t| t.starts_with("Optional<"))
        })
        .map(|f| f["name"].as_str().expect("a field name"))
        .collect();
    assert!(required.contains(&"subject"), "{required:?}");

    let observations: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("fixtures/b10x/observations/github.json"))
            .expect("read fixtures/b10x/observations/github.json"),
    )
    .expect("the observations parse");
    let observations = observations["observations"]
        .as_array()
        .expect("observations");
    assert!(!observations.is_empty());
    for observation in observations {
        let missing: Vec<&str> = required
            .iter()
            .copied()
            .filter(|field| observation.get(*field).is_none())
            .collect();
        assert!(
            missing.is_empty(),
            "{} lacks the required model fields {missing:?}",
            observation["id"]
        );
    }
}
