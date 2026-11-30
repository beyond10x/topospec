//! The parts/links projection of a topology, `topospec-graph/1` (design § 13, § 22 R13).
//!
//! MetaSpec draws a document of one file with `parts` as a mapping and `links` as a list with
//! plain-string ends. The authored `topospec/0.1` declarations stay the source of truth; a
//! [`GraphDocument`] is what `topospec graph --format parts-links` writes from them. MetaSpec
//! gives a link no ID of its own: it derives `<from>-><to>:<carries>` and appends `#<n>` to the
//! n-th link that shares one ([`derived_link_ids`]). The format is documented in
//! `docs/projection.md`.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::model::{
    Binding, ContractKind, EdgeType, EndpointKind, EndpointRef, Layer, Lifecycle,
    RelationshipStatus, Stability, SystemKind,
};
use crate::resolve::Resolved;

/// The format name of the projection.
pub const FORMAT: &str = "topospec-graph/1";

/// One `topospec-graph/1` document: the whole topology as parts and links.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GraphDocument {
    pub format: &'static str,
    /// The ecosystem's name, or its ID when it has none.
    pub ecosystem: String,
    /// The ecosystem's purpose; absent when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub source: Source,
    /// Every system, capability and contract, by ID.
    pub parts: BTreeMap<String, Part>,
    /// One link per relationship, sorted by relationship ID.
    pub links: Vec<Link>,
}

/// The authored topology a projection was made from, by what identifies it, not by the path it
/// was read from, so the bytes do not depend on how or where the file was named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    /// The digest of the merged topology, as `topospec validate --digest` prints it.
    pub digest: String,
}

/// A part: its block and its fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "block", rename_all = "lowercase")]
pub enum Part {
    System(SystemPart),
    Capability(CapabilityPart),
    Contract(ContractPart),
}

impl Part {
    /// The endpoint kind that names this part.
    pub fn kind(&self) -> EndpointKind {
        match self {
            Self::System(_) => EndpointKind::System,
            Self::Capability(_) => EndpointKind::Capability,
            Self::Contract(_) => EndpointKind::Contract,
        }
    }
}

/// The fields of a system (§ 6.1, § 6.3); its capabilities and contracts are parts of their own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SystemPart {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub kind: SystemKind,
    pub domain: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<Layer>,
    pub lifecycle: Lifecycle,
    pub owner: String,
    pub purpose: String,
    pub bindings: Vec<Binding>,
}

/// The fields of a capability (§ 6.4) and the system that provides it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CapabilityPart {
    #[serde(rename = "in")]
    pub provider: String,
    pub context: String,
}

/// The fields of a contract (§ 6.5) and the system that provides it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContractPart {
    #[serde(rename = "in")]
    pub provider: String,
    pub kind: ContractKind,
    pub stability: Stability,
    pub reference: String,
}

/// A link: one relationship and its ends. An end that names a part of its own endpoint kind (a
/// system end after its aliases) is that part's ID; every other end is `<kind> <id>`, as
/// `docs/graph.md` labels a node, which holds a space and so is the key of no part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Link {
    pub from: String,
    pub to: String,
    /// The edge type.
    pub carries: EdgeType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RelationshipStatus>,
    /// The relationship's own ID.
    pub relationship: String,
}

impl GraphDocument {
    /// The projection of `resolved`. It holds no path of the file it was read from.
    pub fn project(resolved: &Resolved) -> Self {
        let topology = &resolved.topology;
        let mut parts = BTreeMap::new();
        for system in &topology.systems {
            parts.insert(
                system.id.clone(),
                Part::System(SystemPart {
                    name: system.name.clone(),
                    kind: system.kind,
                    domain: system.domain.clone(),
                    layer: system.layer,
                    lifecycle: system.lifecycle,
                    owner: system.owner.clone(),
                    purpose: system.purpose.clone(),
                    bindings: system.bindings.clone(),
                }),
            );
            for c in &system.capabilities {
                parts.insert(
                    c.id.clone(),
                    Part::Capability(CapabilityPart {
                        provider: system.id.clone(),
                        context: c.context.clone(),
                    }),
                );
            }
            for c in &system.contracts {
                parts.insert(
                    c.id.clone(),
                    Part::Contract(ContractPart {
                        provider: system.id.clone(),
                        kind: c.kind,
                        stability: c.stability,
                        reference: c.reference.clone(),
                    }),
                );
            }
        }
        let end = |end: &EndpointRef| -> String {
            let id = match end.kind {
                EndpointKind::System => resolved.aliases.get(&end.id).unwrap_or(&end.id),
                _ => &end.id,
            };
            match parts.get(id) {
                Some(part) if part.kind() == end.kind => id.clone(),
                _ => format!("{} {}", end.kind, end.id),
            }
        };
        let mut links: Vec<Link> = topology
            .relationships
            .iter()
            .map(|r| Link {
                from: end(&r.source),
                to: end(&r.target),
                carries: r.edge_type,
                status: r.status,
                relationship: r.id.clone(),
            })
            .collect();
        links.sort_by(|a, b| a.relationship.cmp(&b.relationship));
        Self {
            format: FORMAT,
            ecosystem: topology
                .ecosystem
                .name
                .clone()
                .unwrap_or_else(|| topology.ecosystem.id.clone()),
            summary: topology.ecosystem.purpose.clone(),
            source: Source {
                digest: topology.digest(),
            },
            parts,
            links,
        }
    }

    /// The document as YAML, the bytes `topospec graph --format parts-links` writes.
    pub fn to_yaml(&self) -> String {
        serde_yaml_ng::to_string(self).expect("a graph document serializes")
    }

    /// The derived link ID of each relationship, by relationship ID.
    pub fn link_ids(&self) -> BTreeMap<String, String> {
        self.links
            .iter()
            .map(|l| l.relationship.clone())
            .zip(derived_link_ids(&self.links))
            .collect()
    }
}

/// The ID MetaSpec derives for each of `links`, in their order: `<from>-><to>:<carries>`, and for
/// the n-th link (n from 2, counted in this order) whose text an earlier link has, that text and
/// `#<n>`.
pub fn derived_link_ids(links: &[Link]) -> Vec<String> {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    links
        .iter()
        .map(|l| {
            let text = format!("{}->{}:{}", l.from, l.to, l.carries);
            let n = seen.entry(text.clone()).or_insert(0);
            *n += 1;
            if *n == 1 { text } else { format!("{text}#{n}") }
        })
        .collect()
}
