//! Tests of `topospec_core::observe`: the JSON form of an observation set, and the committed
//! observations of the b10x fixture.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use topospec_core::load::load_and_resolve_file;
use topospec_core::model::{BindingKind, EndpointKind, EndpointRef};
use topospec_core::observe::{
    Assertion, Attribution, Observation, ObservationSet, RepositoryAssertion, SCHEMA, Visibility,
    is_commit,
};

const COMMIT_A: &str = "0123456789abcdef0123456789abcdef01234567";
const COMMIT_B: &str = "89abcdef0123456789abcdef0123456789abcdef";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn observation(system: &str, name: &str, revision: &str) -> Observation {
    Observation {
        id: format!("github:{system}/repository"),
        subject: EndpointRef {
            kind: EndpointKind::System,
            id: system.to_string(),
        },
        assertion: Assertion::Repository(RepositoryAssertion {
            binding: format!("{system}/repository"),
            locator: format!("https://github.com/example-org/{name}"),
            repository: format!("example-org/{name}"),
            visibility: Visibility::Public,
            archived: false,
            default_branch: "main".to_string(),
        }),
        source: format!("https://github.com/example-org/{name}"),
        revision: revision.to_string(),
        collector: "topospec-github@0.1.0".to_string(),
        observed_at: "2026-11-30T12:00:00Z".to_string(),
        confidence: "exact-api".to_string(),
        attribution: Attribution::Exact,
        artifact_digest: None,
    }
}

#[test]
fn a_set_is_sorted_by_id_and_round_trips_through_its_json_form() {
    let set = ObservationSet::new(vec![
        observation("demo:beta", "beta", COMMIT_B),
        observation("demo:alpha", "alpha", COMMIT_A),
    ])
    .expect("a valid set");
    let ids: Vec<&str> = set.observations().iter().map(|o| o.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "github:demo:alpha/repository",
            "github:demo:beta/repository"
        ]
    );

    let json = set.to_json();
    assert!(json.ends_with("}\n"), "no final newline: {json}");
    assert!(
        json.contains(&format!("\"schema\": \"{SCHEMA}\"")),
        "no schema: {json}"
    );
    assert!(json.contains("\"type\": \"repository\""), "{json}");
    assert_eq!(ObservationSet::from_json(&json), Ok(set));
}

#[test]
fn two_observations_with_one_id_are_refused() {
    let refusal = ObservationSet::new(vec![
        observation("demo:alpha", "alpha", COMMIT_A),
        observation("demo:alpha", "alpha", COMMIT_B),
    ])
    .expect_err("a duplicate ID");
    assert!(
        refusal.message.contains("github:demo:alpha/repository"),
        "{refusal}"
    );
}

#[test]
fn a_malformed_field_is_refused_with_its_path() {
    for (field, bad, path) in [
        ("revision", "main", "$.observations[0].revision"),
        (
            "revision",
            &COMMIT_A.to_uppercase(),
            "$.observations[0].revision",
        ),
        ("revision", &COMMIT_A[..39], "$.observations[0].revision"),
        ("observed_at", "2026-11-30", "$.observations[0].observed_at"),
        (
            "observed_at",
            "2026-11-30T12:00:00+01:00",
            "$.observations[0].observed_at",
        ),
        (
            "collector",
            "topospec-github",
            "$.observations[0].collector",
        ),
        ("id", "github:demo alpha", "$.observations[0].id"),
        ("confidence", "", "$.observations[0].confidence"),
    ] {
        let mut observation = observation("demo:alpha", "alpha", COMMIT_A);
        match field {
            "revision" => observation.revision = bad.to_string(),
            "observed_at" => observation.observed_at = bad.to_string(),
            "collector" => observation.collector = bad.to_string(),
            "confidence" => observation.confidence = bad.to_string(),
            _ => observation.id = bad.to_string(),
        }
        let refusal = ObservationSet::new(vec![observation]).expect_err(bad);
        assert_eq!(refusal.path, path, "{field} = {bad:?}: {refusal}");
    }
}

#[test]
fn the_json_form_refuses_an_unknown_key_a_wrong_schema_and_an_unknown_kind() {
    let good = ObservationSet::new(vec![observation("demo:alpha", "alpha", COMMIT_A)])
        .expect("a valid set")
        .to_json();
    for (from, to) in [
        ("\"archived\": false", "\"archived\": false, \"stars\": 3"),
        (SCHEMA, "topospec-observations/9.9"),
        ("\"kind\": \"system\"", "\"kind\": \"planet\""),
        ("\"type\": \"repository\"", "\"type\": \"weather\""),
        ("\"visibility\": \"public\"", "\"visibility\": \"secret\""),
        (
            "\"attribution\": \"exact\"",
            "\"attribution\": \"probable\"",
        ),
        ("\"confidence\": \"exact-api\",\n", ""),
        (",\n      \"attribution\": \"exact\"", ""),
    ] {
        let bad = good.replacen(from, to, 1);
        assert_ne!(bad, good, "{from} is not in the JSON form");
        assert!(
            ObservationSet::from_json(&bad).is_err(),
            "accepted with {to}: {bad}"
        );
    }
}

/// The two fields of the ESS `Observation` that say how far to trust it (design § 6.6, § 10.3):
/// `confidence` follows `observed_at`, then `attribution`, `exact` or `ambiguous`; both survive
/// the JSON form.
#[test]
fn confidence_and_attribution_are_written_after_observed_at_and_read_back() {
    let mut ambiguous = observation("demo:beta", "alpha", COMMIT_B);
    ambiguous.attribution = Attribution::Ambiguous;
    let set = ObservationSet::new(vec![
        observation("demo:alpha", "alpha", COMMIT_A),
        ambiguous,
    ])
    .expect("a valid set");
    let json = set.to_json();
    assert!(
        json.contains(
            "\"observed_at\": \"2026-11-30T12:00:00Z\",\n      \"confidence\": \"exact-api\",\n      \"attribution\": \"exact\"\n"
        ),
        "{json}"
    );
    assert!(json.contains("\"attribution\": \"ambiguous\""), "{json}");
    assert_eq!(ObservationSet::from_json(&json), Ok(set));
}

/// The optional `artifact_digest` of the ESS `Observation` (design § 10.2 "artifact hashes"):
/// written after `attribution` when there is one, absent from the JSON form when there is none,
/// read back either way; an empty or blank digest is refused with its path.
#[test]
fn an_artifact_digest_is_written_after_attribution_only_when_there_is_one() {
    let mut digested = observation("demo:beta", "beta", COMMIT_B);
    digested.artifact_digest = Some(format!("git-blob:{COMMIT_A}"));
    let set = ObservationSet::new(vec![observation("demo:alpha", "alpha", COMMIT_A), digested])
        .expect("a valid set");
    let json = set.to_json();
    assert!(
        json.contains(&format!(
            "\"attribution\": \"exact\",\n      \"artifact_digest\": \"git-blob:{COMMIT_A}\"\n"
        )),
        "{json}"
    );
    assert_eq!(json.matches("artifact_digest").count(), 1, "{json}");
    assert_eq!(ObservationSet::from_json(&json), Ok(set));

    for bad in ["", " ", "git-blob: x"] {
        let mut observation = observation("demo:alpha", "alpha", COMMIT_A);
        observation.artifact_digest = Some(bad.to_string());
        let refusal = ObservationSet::new(vec![observation]).expect_err(bad);
        assert_eq!(
            refusal.path, "$.observations[0].artifact_digest",
            "{bad:?}: {refusal}"
        );
    }
}

#[test]
fn a_commit_is_40_lowercase_hex_digits() {
    assert!(is_commit(COMMIT_A));
    for bad in [
        "",
        "main",
        &COMMIT_A[..39],
        &format!("{COMMIT_A}0"),
        &COMMIT_A.to_uppercase(),
    ] {
        assert!(!is_commit(bad), "{bad:?}");
    }
}

/// The acceptance of story `github-inventory`: `fixtures/b10x/observations/github.json` holds
/// one observation per repository binding of `fixtures/b10x/`, each at a 40-hex commit. That the
/// commit exists in its public repository is shown by the recorded API responses under
/// `fixtures/adapters/github/b10x/`, which replay to this file (`topospec-cli`, `observe`).
#[test]
fn the_b10x_observations_hold_one_per_repository_binding_at_a_commit() {
    let root = repo_root();
    let resolved =
        load_and_resolve_file(&root.join("fixtures/b10x/ecosystem.yaml")).expect("b10x loads");
    let declared: BTreeSet<(String, String, String)> = resolved
        .topology
        .systems
        .iter()
        .flat_map(|system| {
            system
                .bindings
                .iter()
                .filter(|b| b.kind == BindingKind::Repository)
                .map(|b| (system.id.clone(), b.id.clone(), b.locator.clone()))
        })
        .collect();
    assert_eq!(declared.len(), 6, "the b10x fixture names six repositories");

    let text = std::fs::read_to_string(root.join("fixtures/b10x/observations/github.json"))
        .expect("read fixtures/b10x/observations/github.json");
    let set = ObservationSet::from_json(&text).expect("the committed observations are valid");
    assert_eq!(
        set.to_json(),
        text,
        "the committed file is not in its canonical form"
    );

    let observed: BTreeSet<(String, String, String)> = set
        .observations()
        .iter()
        .map(|o| {
            let Assertion::Repository(a) = &o.assertion else {
                panic!("{}: not a repository assertion", o.id);
            };
            assert_eq!(o.subject.kind, EndpointKind::System, "{}", o.id);
            assert!(is_commit(&o.revision), "{}: {}", o.id, o.revision);
            assert_eq!(a.visibility, Visibility::Public, "{}", o.id);
            assert_eq!(o.source, a.locator, "{}: renamed or moved", o.id);
            assert_eq!(o.confidence, "exact-api", "{}", o.id);
            assert_eq!(
                o.attribution,
                Attribution::Exact,
                "{}: one system each",
                o.id
            );
            (o.subject.id.clone(), a.binding.clone(), a.locator.clone())
        })
        .collect();
    assert_eq!(set.observations().len(), observed.len());
    assert_eq!(observed, declared);
}
