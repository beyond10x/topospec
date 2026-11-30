//! Typed entities, relationships, schema versions and canonical serialization.
//!
//! The types mirror the ESS system in `spec/` (one domain per block, design § 22 R13) for the
//! nouns the first slice reads from a declaration file (design § 6, § 8). The authored form is
//! described in `docs/format.md`.

use std::fmt;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::policy::Policy;

/// The one schema version this crate reads.
pub const SCHEMA: &str = "topospec/0.1";

/// A closed set of wire values: each variant has one spelling, and a value outside the set is
/// refused (design § 22 R10).
macro_rules! closed_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $wire:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            /// Every variant, in declaration order.
            pub const ALL: &[$name] = &[$($name::$variant),+];

            /// The spelling of the variant in a declaration file.
            pub fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $wire),+
                }
            }

            /// The variant spelled `wire`, if any.
            pub fn from_wire(wire: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|v| v.as_str() == wire)
            }
        }

        impl Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

pub(crate) use closed_enum;

closed_enum! {
    /// The primary kind of a system (§ 6.3).
    SystemKind {
        Specification => "specification",
        Library => "library",
        Runtime => "runtime",
        Service => "service",
        Tool => "tool",
        Application => "application",
        Documentation => "documentation",
        Research => "research",
    }
}

closed_enum! {
    /// The layer of a system (§ 6.3, § 9.3).
    Layer {
        Semantics => "semantics",
        Primitives => "primitives",
        Execution => "execution",
        Composition => "composition",
        Experience => "experience",
    }
}

closed_enum! {
    /// The six default lifecycle states of a system (§ 6.3, § 11.1): the states of an ecosystem
    /// that declares no lifecycle of its own (`crate::lifecycle`, design § 22 R30).
    Lifecycle {
        Experimental => "experimental",
        Incubating => "incubating",
        Validated => "validated",
        Graduated => "graduated",
        Deprecated => "deprecated",
        Retired => "retired",
    }
}

closed_enum! {
    /// The kind of a binding (§ 6.6).
    BindingKind {
        Repository => "repository",
        RepositorySubpath => "repository_subpath",
        Package => "package",
        ContainerImage => "container_image",
        Deployment => "deployment",
        DocumentationSite => "documentation_site",
        SourceArchive => "source_archive",
    }
}

closed_enum! {
    /// The kind of a contract (§ 6.5).
    ContractKind {
        PackageApi => "package_api",
        Protocol => "protocol",
        ServiceApi => "service_api",
        EventSchema => "event_schema",
        SpecificationSchema => "specification_schema",
        Cli => "cli",
        PluginInterface => "plugin_interface",
        DataFormat => "data_format",
    }
}

closed_enum! {
    /// The stability of a contract (§ 6.3).
    Stability {
        Internal => "internal",
        Unstable => "unstable",
        Stable => "stable",
    }
}

closed_enum! {
    /// What an edge endpoint is (§ 7, § 22 R10).
    EndpointKind {
        System => "system",
        Capability => "capability",
        Contract => "contract",
        Component => "component",
        Authority => "authority",
        Infrastructure => "infrastructure",
        Artifact => "artifact",
    }
}

closed_enum! {
    /// The 14 edge types of the relationship algebra (§ 7).
    EdgeType {
        BuildDependsOn => "build_depends_on",
        TestDependsOn => "test_depends_on",
        UsesContract => "uses_contract",
        RequiresCapability => "requires_capability",
        ProvidesCapability => "provides_capability",
        Realizes => "realizes",
        RuntimeCalls => "runtime_calls",
        PublishesEvent => "publishes_event",
        SubscribesEvent => "subscribes_event",
        DeploysOn => "deploys_on",
        Contains => "contains",
        GovernedBy => "governed_by",
        Supersedes => "supersedes",
        GeneratedFrom => "generated_from",
    }
}

closed_enum! {
    /// Whether a declared relationship is intended yet (§ 8): a proposed edge does not authorize
    /// a dependency in strict mode until it is accepted.
    RelationshipStatus {
        Proposed => "proposed",
        Accepted => "accepted",
    }
}

closed_enum! {
    /// The stable code of a diagnostic. Each code has a `fixtures/validate/fail-<code>.yaml`.
    Code {
        DuplicateKey => "TS-DUPLICATE-KEY",
        Yaml => "TS-YAML",
        Schema => "TS-SCHEMA",
        DuplicateId => "TS001",
        Unresolved => "TS002",
        AliasAmbiguous => "TS-ALIAS-AMBIGUOUS",
        AliasCycle => "TS-ALIAS-CYCLE",
        IdChars => "TS-ID-CHARS",
        Qualifier => "TS-QUALIFIER",
        InputSize => "TS-INPUT-SIZE",
        File => "TS-FILE",
    }
}

/// A topology read from one declaration file and the system files it names, in canonical order:
/// every list sorted by its key. Which file declared what is not part of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Topology {
    pub schema: String,
    pub ecosystem: Ecosystem,
    pub systems: Vec<System>,
    pub aliases: Vec<Alias>,
    pub relationships: Vec<Relationship>,
    /// The policies of the topology (§ 9.1); absent from the canonical form when there are none,
    /// so a topology without policies keeps the digest it had before policies were read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub policies: Vec<Policy>,
}

/// The governance scope of the topology (§ 6.1), with the system lifecycle and the assessments
/// it declares (design § 22 R30). Both are absent from the canonical form when it declares none,
/// so such a topology keeps the digest it had before they were read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ecosystem {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_lifecycle: Option<SystemLifecycle>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assessments: Vec<AssessmentKind>,
}

/// The lifecycle an ecosystem declares for its systems, in place of the six default states and
/// their transitions (§ 6.3, § 11.1; design § 22 R30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SystemLifecycle {
    pub states: Vec<DeclaredState>,
    pub transitions: Vec<DeclaredTransition>,
}

/// A state of a declared lifecycle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeclaredState {
    pub name: String,
    pub requirements: Vec<String>,
    /// The organization a system in the state belongs to; absent where the state keeps the
    /// system's organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// Whether no transition leaves the state.
    pub terminal: bool,
}

/// A transition of a declared lifecycle, from one declared state to another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeclaredTransition {
    pub from: String,
    pub to: String,
    pub requirements: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// An assessment an ecosystem declares, with the readings a system's assessment of its name may
/// give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AssessmentKind {
    pub name: String,
    pub readings: Vec<String>,
}

/// A system (§ 6.1, § 6.3) with the bindings, capabilities and contracts it holds, and the
/// assessments it records (design § 22 R30). `lifecycle` is a state of the lifecycle its ecosystem
/// declares, or of the six default states (`crate::lifecycle` checks which).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct System {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub kind: SystemKind,
    pub domain: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<Layer>,
    pub lifecycle: String,
    pub owner: String,
    pub purpose: String,
    pub bindings: Vec<Binding>,
    pub capabilities: Vec<Capability>,
    pub contracts: Vec<Contract>,
    /// Absent from the canonical form when empty, so a system without assessments keeps its
    /// digest.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assessments: Vec<Assessment>,
}

/// An assessment a system records: an assessment its ecosystem declares, one of the readings
/// declared for it, and why (design § 22 R30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Assessment {
    pub name: String,
    pub reading: String,
    pub reason: String,
}

/// A physical realization of the system that holds it (§ 6.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Binding {
    pub id: String,
    pub kind: BindingKind,
    pub locator: String,
}

/// A capability the system that holds it provides (§ 6.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Capability {
    pub id: String,
    pub context: String,
}

/// A contract the system that holds it provides (§ 6.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Contract {
    pub id: String,
    pub kind: ContractKind,
    pub stability: Stability,
    pub reference: String,
}

/// Another name of a system: `target` is a system ID or another alias (§ 6.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Alias {
    pub name: String,
    pub target: String,
}

/// A typed directed edge (§ 7), with its status and the justification that motivates it (§ 7,
/// § 8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Relationship {
    pub id: String,
    #[serde(rename = "type")]
    pub edge_type: EdgeType,
    pub source: EndpointRef,
    pub target: EndpointRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RelationshipStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub justification: Option<String>,
}

/// An endpoint of a relationship: its kind and its ID (§ 22 R10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EndpointRef {
    pub kind: EndpointKind,
    pub id: String,
}

impl Topology {
    /// The canonical form: JSON with object keys sorted, no whitespace, lists in canonical order.
    pub fn canonical_json(&self) -> String {
        let value = serde_json::to_value(self).expect("a topology serializes");
        let mut out = String::new();
        write_canonical(&value, &mut out);
        out
    }

    /// `sha256:<hex>` of the canonical form.
    pub fn digest(&self) -> String {
        let hash = Sha256::digest(self.canonical_json().as_bytes());
        let mut out = String::from("sha256:");
        for byte in hash {
            out.push_str(&format!("{byte:02x}"));
        }
        out
    }
}

/// Writes `value` with object keys in byte order, whatever order the JSON map keeps.
fn write_canonical(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, key) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::Value::String((*key).clone()).to_string());
                out.push(':');
                write_canonical(&map[*key], out);
            }
            out.push('}');
        }
        serde_json::Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// One finding about a declaration file: `<code> <path>: <message>`. `path` is a location in the
/// document, `$` for its root; a list item is named by its `id` (or an alias by its `name`) where
/// it has one, else by its index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: Code,
    pub path: String,
    pub message: String,
}

impl Diagnostic {
    pub fn new(code: Code, path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            path: path.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for Diagnostic {
    /// One line: control characters and Unicode line and paragraph separators in the path and the
    /// message are escaped (`\n`, `\r`, `\t`, else `\u{hex}`), so input text cannot split a
    /// finding or forge another.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ", self.code)?;
        write_escaped(f, &self.path)?;
        f.write_str(": ")?;
        write_escaped(f, &self.message)
    }
}

pub(crate) fn write_escaped(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    for c in text.chars() {
        match c {
            '\n' => f.write_str("\\n")?,
            '\r' => f.write_str("\\r")?,
            '\t' => f.write_str("\\t")?,
            c if c.is_control() || c == '\u{2028}' || c == '\u{2029}' => {
                write!(f, "\\u{{{:x}}}", c as u32)?
            }
            c => write!(f, "{c}")?,
        }
    }
    Ok(())
}

impl Ord for Diagnostic {
    /// The canonical order: by code, then path, then message.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.code.as_str(), &self.path, &self.message).cmp(&(
            other.code.as_str(),
            &other.path,
            &other.message,
        ))
    }
}

impl PartialOrd for Diagnostic {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Sorts `diagnostics` canonically and drops repeats.
pub fn canonical_order(mut diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    diagnostics.sort();
    diagnostics.dedup();
    diagnostics
}
