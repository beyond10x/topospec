//! Observation records and the provenance of discovered facts (design § 10.2, § 10.3).
//!
//! An observation is one assertion about the realization of an entity, read by one collector at
//! one immutable revision (`spec/5-evidence/observation.yaml`, `Observation`). A set of
//! observations has one JSON form, `topospec-observations/0.1`, described in
//! `docs/observations.md`. This module reads and writes that form; it does no network IO.
//! Adapters that collect observations live in `topospec-adapters`.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::load::MAX_INPUT_BYTES;
use crate::model::{EndpointKind, EndpointRef};
use crate::resolve::is_id;

/// The schema version of the JSON form of an observation set.
pub const SCHEMA: &str = "topospec-observations/0.1";

/// Observations, sorted by ID; no two share an ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationSet {
    observations: Vec<Observation>,
}

/// One evidence-backed assertion about an entity at one revision (§ 6.1, § 10.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Observation {
    pub id: String,
    pub subject: EndpointRef,
    pub assertion: Assertion,
    /// Where the evidence was read: for a repository, its URL as the host names it.
    pub source: String,
    /// The immutable revision the evidence was read at: a 40-hex commit.
    pub revision: String,
    /// The collector and its version, `<name>@<version>`.
    pub collector: String,
    /// When the collector read the evidence, `YYYY-MM-DDTHH:MM:SSZ`.
    pub observed_at: String,
    /// How sure the collector is of the assertion, such as `exact-manifest` (§ 10.3).
    pub confidence: String,
    /// Whether the observation is attributable to its subject alone (§ 6.6).
    pub attribution: Attribution,
    /// The hash of the artifact the evidence was read from, where there is one (§ 10.2), such as
    /// `git-blob:<40 hex>` for a file of a Git tree; absent from the JSON form when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artifact_digest: Option<String>,
}

/// Whether an observation is attributable to its subject or ambiguous, as an observation of a
/// repository bound to several systems is (§ 6.6; `topospec.shared.Attribution`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attribution {
    Exact,
    Ambiguous,
}

/// What an observation asserts, typed by its `type` (§ 22 R10 item 7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Assertion {
    /// A repository binding exists on its host with these settings; the observation's revision
    /// is the head commit of its default branch.
    Repository(RepositoryAssertion),
    /// A manifest of the subject declares a dependency that builds with it (§ 7, § 10.3).
    BuildDependsOn(DependencyAssertion),
    /// A manifest of the subject declares a dependency that its tests build with (§ 7).
    TestDependsOn(DependencyAssertion),
}

/// One dependency declared in a manifest, attributed to the system `target` (§ 10.2, § 10.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DependencyAssertion {
    /// The ID of the system the dependency is attributed to.
    pub target: String,
    /// The manifest that declares it, relative to the repository root.
    pub path: String,
    /// Where in the manifest, as a key path: `dependencies.serde`.
    pub locator: String,
    /// The package whose manifest declares it.
    pub package: String,
    /// The name of the package depended on.
    pub dependency: String,
    pub source: DependencySource,
    /// The feature and target conditions it is declared under; empty when it always applies.
    pub conditions: Vec<String>,
    /// The key path of the `[patch]` entry of the workspace root manifest that replaces its
    /// source, `patch.crates-io.serde`; absent when none does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
}

/// Where a dependency is read from: a Git repository at a reference, a path, or a registry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DependencySource {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rev: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// A registry other than the default one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registry: Option<String>,
}

/// The hosting facts of one repository binding (§ 10.2: inventory, default branch, archive state).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepositoryAssertion {
    /// The ID of the repository binding observed.
    pub binding: String,
    /// The binding's locator as declared.
    pub locator: String,
    /// `<owner>/<name>` as the host names the repository now; differs from the locator after a
    /// rename or a transfer.
    pub repository: String,
    pub visibility: Visibility,
    pub archived: bool,
    pub default_branch: String,
}

/// Who can read a repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Private,
    Internal,
}

impl Visibility {
    /// The variant spelled `wire`, if any.
    pub fn from_wire(wire: &str) -> Option<Self> {
        match wire {
            "public" => Some(Self::Public),
            "private" => Some(Self::Private),
            "internal" => Some(Self::Internal),
            _ => None,
        }
    }
}

/// Why an observation set or its JSON form is refused: where, and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub path: String,
    pub message: String,
}

impl Refusal {
    fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

/// The JSON form as read: kinds still text, so that a refusal names the field.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireSet {
    schema: String,
    observations: Vec<WireObservation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireObservation {
    id: String,
    subject: WireEndpoint,
    assertion: Assertion,
    source: String,
    revision: String,
    collector: String,
    observed_at: String,
    confidence: String,
    attribution: Attribution,
    #[serde(default)]
    artifact_digest: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireEndpoint {
    kind: String,
    id: String,
}

#[derive(Serialize)]
struct OutSet<'a> {
    schema: &'static str,
    observations: &'a [Observation],
}

impl ObservationSet {
    /// The set of `observations`, sorted by ID; refused when one is malformed or two share an ID.
    /// A refusal's path indexes `observations` as given.
    pub fn new(mut observations: Vec<Observation>) -> Result<Self, Refusal> {
        let mut seen = BTreeSet::new();
        for (index, observation) in observations.iter().enumerate() {
            check(&format!("$.observations[{index}]"), observation)?;
            if !seen.insert(observation.id.as_str()) {
                return Err(Refusal::new(
                    format!("$.observations[{index}].id"),
                    format!("the ID {} is given twice", observation.id),
                ));
            }
        }
        observations.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self { observations })
    }

    /// The observations, sorted by ID.
    pub fn observations(&self) -> &[Observation] {
        &self.observations
    }

    /// The JSON form: two-space indented, keys in the order of the record, a final newline.
    pub fn to_json(&self) -> String {
        let out = OutSet {
            schema: SCHEMA,
            observations: &self.observations,
        };
        let mut text = serde_json::to_string_pretty(&out).expect("an observation set serializes");
        text.push('\n');
        text
    }

    /// Reads the JSON form; refuses an unknown key, a malformed value or a duplicate ID. A text
    /// over the input bound of a declaration file (16 MiB) is refused before it is parsed.
    pub fn from_json(text: &str) -> Result<Self, Refusal> {
        if text.len() > MAX_INPUT_BYTES {
            return Err(Refusal::new(
                "$",
                format!("over {MAX_INPUT_BYTES} bytes ({} bytes)", text.len()),
            ));
        }
        let wire: WireSet =
            serde_json::from_str(text).map_err(|error| Refusal::new("$", error.to_string()))?;
        if wire.schema != SCHEMA {
            return Err(Refusal::new(
                "$.schema",
                format!("{:?} is not {SCHEMA}", wire.schema),
            ));
        }
        let mut observations = Vec::with_capacity(wire.observations.len());
        for (index, o) in wire.observations.into_iter().enumerate() {
            let Some(kind) = EndpointKind::from_wire(&o.subject.kind) else {
                return Err(Refusal::new(
                    format!("$.observations[{index}].subject.kind"),
                    format!("{:?} is not an endpoint kind", o.subject.kind),
                ));
            };
            observations.push(Observation {
                id: o.id,
                subject: EndpointRef {
                    kind,
                    id: o.subject.id,
                },
                assertion: o.assertion,
                source: o.source,
                revision: o.revision,
                collector: o.collector,
                observed_at: o.observed_at,
                confidence: o.confidence,
                attribution: o.attribution,
                artifact_digest: o.artifact_digest,
            });
        }
        Self::new(observations)
    }
}

/// Refuses a malformed field of `observation`, at `path`.
fn check(path: &str, observation: &Observation) -> Result<(), Refusal> {
    let refuse =
        |field: &str, message: String| Err(Refusal::new(format!("{path}.{field}"), message));
    if !is_id(&observation.id) {
        return refuse("id", format!("{:?} is not an ID", observation.id));
    }
    if !is_id(&observation.subject.id) {
        return refuse(
            "subject.id",
            format!("{:?} is not an ID", observation.subject.id),
        );
    }
    match &observation.assertion {
        Assertion::Repository(repository) => {
            if !is_id(&repository.binding) {
                return refuse(
                    "assertion.binding",
                    format!("{:?} is not an ID", repository.binding),
                );
            }
        }
        Assertion::BuildDependsOn(dependency) | Assertion::TestDependsOn(dependency) => {
            if !is_id(&dependency.target) {
                return refuse(
                    "assertion.target",
                    format!("{:?} is not an ID", dependency.target),
                );
            }
            if dependency.path.is_empty() || dependency.locator.is_empty() {
                return refuse(
                    "assertion",
                    "a dependency names its manifest path and locator".to_string(),
                );
            }
        }
    }
    if observation.source.is_empty() {
        return refuse("source", "is empty".to_string());
    }
    if !is_commit(&observation.revision) {
        return refuse(
            "revision",
            format!("{:?} is not a 40-hex commit", observation.revision),
        );
    }
    let collector = observation.collector.split_once('@');
    if !collector.is_some_and(|(name, version)| !name.is_empty() && !version.is_empty()) {
        return refuse(
            "collector",
            format!("{:?} is not <name>@<version>", observation.collector),
        );
    }
    if !is_timestamp(&observation.observed_at) {
        return refuse(
            "observed_at",
            format!(
                "{:?} is not a UTC time YYYY-MM-DDTHH:MM:SSZ",
                observation.observed_at
            ),
        );
    }
    if observation.confidence.trim().is_empty() {
        return refuse("confidence", "is empty".to_string());
    }
    if let Some(digest) = &observation.artifact_digest
        && (digest.is_empty() || digest.chars().any(char::is_whitespace))
    {
        return refuse(
            "artifact_digest",
            format!("{digest:?} is empty or holds white space"),
        );
    }
    Ok(())
}

/// Whether `text` is a full Git commit name: 40 lowercase hex digits.
pub fn is_commit(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `text` is a UTC time `YYYY-MM-DDTHH:MM:SSZ` with fields in range.
pub fn is_timestamp(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 20 {
        return false;
    }
    let shape = b"0000-00-00T00:00:00Z";
    let fits = bytes.iter().zip(shape).all(|(b, s)| match s {
        b'0' => b.is_ascii_digit(),
        _ => b == s,
    });
    if !fits {
        return false;
    }
    let number = |range: std::ops::Range<usize>| -> u32 { text[range].parse().expect("digits") };
    (1..=12).contains(&number(5..7))
        && (1..=31).contains(&number(8..10))
        && number(11..13) < 24
        && number(14..16) < 60
        && number(17..19) < 60
}
