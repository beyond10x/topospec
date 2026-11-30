//! Identity, alias, external reference and declaration composition.
//!
//! Every declared ID (ecosystem, system, binding, capability, contract, relationship, policy,
//! exception, approval) is unique in one namespace (TS001). An alias names a system, directly or
//! through other aliases, without ambiguity (TS-ALIAS-AMBIGUOUS) or a cycle (TS-ALIAS-CYCLE). Every
//! reference TopoSpec owns resolves (TS002), an exception's policy, scope and approvals and the
//! exception an approval approves among them (design § 22 R31); endpoints another specification
//! owns (authority, infrastructure, artifact) are not resolved here. Every ID is an ASCII letter or
//! digit followed by ASCII letters, digits, `.`, `_`, `:`, `/` or `-` (TS-ID-CHARS, design § 22 R9
//! and R11), so it never holds `->`, `#`, `?`, a space, a line break or a character with a
//! Unicode-normalization twin. Every declared system ID carries the qualifier `<ecosystem id>:` of
//! the ecosystem that declares it (TS-QUALIFIER, design § 22 R14); a reference to a system of
//! another ecosystem is not a declaration and is unaffected.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    Approver, Code, Diagnostic, EndpointKind, ExceptionScopeKind, Topology, canonical_order,
};

/// A topology whose identities and references resolve.
#[derive(Debug, Clone)]
pub struct Resolved {
    pub topology: Topology,
    /// Each alias name and the system ID its chain ends at.
    pub aliases: BTreeMap<String, String>,
    /// Each system declared in a system file, by ID, and that file's place in findings,
    /// `$.system_files[<name>]`; empty for a topology not read from files
    /// (`load::load_and_resolve_file` fills it).
    pub system_files: BTreeMap<String, String>,
}

impl Resolved {
    /// The path of the system `id` in findings: `$.systems[<id>]`, rooted at its system file
    /// where it was declared in one.
    pub fn system_path(&self, id: &str) -> String {
        let root = self.system_files.get(id).map_or("$", String::as_str);
        format!("{root}.systems[{id}]")
    }
}

/// Checks identities, aliases and references of `topology`; the diagnostics come sorted.
pub fn resolve(topology: &Topology) -> Result<Resolved, Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    id_chars(topology, &mut diagnostics);
    qualifiers(topology, &mut diagnostics);
    let declared = declared_ids(topology, &mut diagnostics);
    let aliases = resolve_aliases(topology, &declared, &mut diagnostics);
    endpoints(topology, &declared, &aliases, &mut diagnostics);
    exception_references(topology, &declared, &aliases, &mut diagnostics);

    if diagnostics.is_empty() {
        let aliases = aliases
            .into_iter()
            .filter_map(|(name, state)| match state {
                AliasState::System(id) => Some((name.to_string(), id.to_string())),
                AliasState::Broken => None,
            })
            .collect();
        Ok(Resolved {
            topology: topology.clone(),
            aliases,
            system_files: BTreeMap::new(),
        })
    } else {
        Err(canonical_order(diagnostics))
    }
}

/// Every ID-typed field of `topology`, with its path.
fn id_fields(topology: &Topology) -> Vec<(String, &str)> {
    let mut fields = vec![("$.ecosystem.id".to_string(), topology.ecosystem.id.as_str())];
    for state in topology
        .ecosystem
        .system_lifecycle
        .iter()
        .flat_map(|l| &l.states)
    {
        if let Some(organization) = &state.organization {
            fields.push((
                format!(
                    "$.ecosystem.system_lifecycle.states[{}].organization",
                    state.name
                ),
                organization,
            ));
        }
    }
    for system in &topology.systems {
        let path = format!("$.systems[{}]", system.id);
        fields.push((format!("{path}.id"), &system.id));
        fields.push((format!("{path}.domain"), &system.domain));
        fields.push((format!("{path}.owner"), &system.owner));
        for b in &system.bindings {
            fields.push((format!("{path}.bindings[{}].id", b.id), &b.id));
        }
        for c in &system.capabilities {
            fields.push((format!("{path}.capabilities[{}].id", c.id), &c.id));
        }
        for c in &system.contracts {
            fields.push((format!("{path}.contracts[{}].id", c.id), &c.id));
        }
    }
    for alias in &topology.aliases {
        let path = format!("$.aliases[{}]", alias.name);
        fields.push((format!("{path}.name"), &alias.name));
        fields.push((format!("{path}.target"), &alias.target));
    }
    for r in &topology.relationships {
        let path = format!("$.relationships[{}]", r.id);
        fields.push((format!("{path}.id"), &r.id));
        fields.push((format!("{path}.source.id"), &r.source.id));
        fields.push((format!("{path}.target.id"), &r.target.id));
    }
    for p in &topology.policies {
        fields.push((format!("$.policies[{}].id", p.id), &p.id));
    }
    for rule in &topology.ecosystem.approval_rules {
        for approver in &rule.approvers {
            if let Approver::Owner { owner } = approver {
                fields.push((
                    format!(
                        "$.ecosystem.approval_rules[{}].approvers[{owner}].owner",
                        rule.subject
                    ),
                    owner,
                ));
            }
        }
    }
    for e in &topology.exceptions {
        let path = format!("$.exceptions[{}]", e.id);
        fields.push((format!("{path}.id"), &e.id));
        fields.push((format!("{path}.policy_id"), &e.policy_id));
        fields.push((format!("{path}.scope.id"), &e.scope.id));
        for approval in &e.approval {
            fields.push((format!("{path}.approval[{approval}]"), approval));
        }
    }
    for a in &topology.approvals {
        let path = format!("$.approvals[{}]", a.id);
        fields.push((format!("{path}.id"), &a.id));
        fields.push((format!("{path}.approver"), &a.approver));
        fields.push((format!("{path}.subject.id"), &a.subject.id));
    }
    fields
}

/// Whether `id` is `^[A-Za-z0-9][A-Za-z0-9._:/-]*$` (design § 22 R11).
pub fn is_id(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '-'))
}

fn id_chars(topology: &Topology, diagnostics: &mut Vec<Diagnostic>) {
    for (path, id) in id_fields(topology) {
        if !is_id(id) {
            diagnostics.push(Diagnostic::new(
                Code::IdChars,
                path,
                format!(
                    "ID `{id}` is not an ID: an ASCII letter or digit, then ASCII letters, digits, `.`, `_`, `:`, `/` or `-`"
                ),
            ));
        }
    }
}

/// Reports each declared system whose ID does not start with `<ecosystem id>:` followed by at
/// least one character (design § 22 R14). An ID outside the ID characters is TS-ID-CHARS's alone.
fn qualifiers(topology: &Topology, diagnostics: &mut Vec<Diagnostic>) {
    let qualifier = format!("{}:", topology.ecosystem.id);
    for system in &topology.systems {
        let id = system.id.as_str();
        let qualified = id
            .strip_prefix(&qualifier)
            .is_some_and(|local| !local.is_empty());
        if is_id(id) && !qualified {
            diagnostics.push(Diagnostic::new(
                Code::Qualifier,
                format!("$.systems[{id}].id"),
                format!(
                    "system ID `{id}` does not start with `{qualifier}`, the qualifier of the ecosystem that declares it"
                ),
            ));
        }
    }
}

/// The IDs a topology declares, by kind.
struct Declared<'a> {
    all: BTreeSet<&'a str>,
    systems: BTreeSet<&'a str>,
    capabilities: BTreeSet<&'a str>,
    contracts: BTreeSet<&'a str>,
    relationships: BTreeSet<&'a str>,
    policies: BTreeSet<&'a str>,
    exceptions: BTreeSet<&'a str>,
    approvals: BTreeSet<&'a str>,
}

/// Collects the declared IDs and reports each ID declared more than once (TS001), at the first
/// of its locations.
fn declared_ids<'a>(topology: &'a Topology, diagnostics: &mut Vec<Diagnostic>) -> Declared<'a> {
    let mut locations: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut declare = |id: &'a str, path: String| locations.entry(id).or_default().push(path);
    declare(&topology.ecosystem.id, "$.ecosystem".to_string());
    let mut declared = Declared {
        all: BTreeSet::new(),
        systems: BTreeSet::new(),
        capabilities: BTreeSet::new(),
        contracts: BTreeSet::new(),
        relationships: topology
            .relationships
            .iter()
            .map(|r| r.id.as_str())
            .collect(),
        policies: topology.policies.iter().map(|p| p.id.as_str()).collect(),
        exceptions: topology.exceptions.iter().map(|e| e.id.as_str()).collect(),
        approvals: topology.approvals.iter().map(|a| a.id.as_str()).collect(),
    };
    for system in &topology.systems {
        let path = format!("$.systems[{}]", system.id);
        declared.systems.insert(&system.id);
        for b in &system.bindings {
            declare(&b.id, format!("{path}.bindings[{}]", b.id));
        }
        for c in &system.capabilities {
            declared.capabilities.insert(&c.id);
            declare(&c.id, format!("{path}.capabilities[{}]", c.id));
        }
        for c in &system.contracts {
            declared.contracts.insert(&c.id);
            declare(&c.id, format!("{path}.contracts[{}]", c.id));
        }
        declare(&system.id, path);
    }
    for r in &topology.relationships {
        declare(&r.id, format!("$.relationships[{}]", r.id));
    }
    for p in &topology.policies {
        declare(&p.id, format!("$.policies[{}]", p.id));
    }
    for e in &topology.exceptions {
        declare(&e.id, format!("$.exceptions[{}]", e.id));
    }
    for a in &topology.approvals {
        declare(&a.id, format!("$.approvals[{}]", a.id));
    }
    for (id, mut paths) in locations {
        declared.all.insert(id);
        if paths.len() > 1 {
            paths.sort();
            diagnostics.push(Diagnostic::new(
                Code::DuplicateId,
                paths[0].clone(),
                format!("ID `{id}` is declared {} times", paths.len()),
            ));
        }
    }
    declared
}

/// Where an alias chain ends: at a system, or at a defect reported once elsewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AliasState<'a> {
    System(&'a str),
    Broken,
}

fn resolve_aliases<'a>(
    topology: &'a Topology,
    declared: &Declared<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeMap<&'a str, AliasState<'a>> {
    let mut targets: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for alias in &topology.aliases {
        targets
            .entry(alias.name.as_str())
            .or_default()
            .push(alias.target.as_str());
    }

    let mut ambiguous: BTreeSet<&str> = BTreeSet::new();
    for (name, list) in &targets {
        let path = format!("$.aliases[{name}]");
        let distinct: BTreeSet<&str> = list.iter().copied().collect();
        if distinct.len() > 1 {
            let names: Vec<&str> = distinct.into_iter().collect();
            diagnostics.push(Diagnostic::new(
                Code::AliasAmbiguous,
                path.clone(),
                format!(
                    "alias `{name}` names {} targets: {}",
                    names.len(),
                    names.join(", ")
                ),
            ));
            ambiguous.insert(name);
        } else if list.len() > 1 {
            diagnostics.push(Diagnostic::new(
                Code::AliasAmbiguous,
                path.clone(),
                format!("alias `{name}` is declared {} times", list.len()),
            ));
            ambiguous.insert(name);
        }
        if declared.all.contains(name) {
            diagnostics.push(Diagnostic::new(
                Code::AliasAmbiguous,
                path,
                format!("alias `{name}` is also a declared ID"),
            ));
            ambiguous.insert(name);
        }
    }

    let mut states = BTreeMap::new();
    let mut cycles: BTreeSet<Vec<&str>> = BTreeSet::new();
    for &start in targets.keys() {
        let mut chain: Vec<&str> = vec![start];
        let state = loop {
            let current = *chain.last().expect("a chain has a start");
            if ambiguous.contains(current) {
                break AliasState::Broken;
            }
            let target = targets[current][0];
            if ambiguous.contains(target) {
                break AliasState::Broken;
            }
            if declared.systems.contains(target) {
                break AliasState::System(target);
            }
            if !targets.contains_key(target) {
                diagnostics.push(Diagnostic::new(
                    Code::Unresolved,
                    format!("$.aliases[{current}].target"),
                    format!("`{target}` is neither a system nor an alias"),
                ));
                break AliasState::Broken;
            }
            if let Some(at) = chain.iter().position(|name| *name == target) {
                let mut members: Vec<&str> = chain[at..].to_vec();
                members.sort();
                cycles.insert(members);
                break AliasState::Broken;
            }
            chain.push(target);
        };
        states.insert(start, state);
    }

    for members in cycles {
        let first = members[0];
        let mut walk = vec![first];
        let mut current = first;
        loop {
            current = targets[current][0];
            walk.push(current);
            if current == first {
                break;
            }
        }
        diagnostics.push(Diagnostic::new(
            Code::AliasCycle,
            format!("$.aliases[{first}]"),
            format!("alias chain returns to its start: {}", walk.join(", ")),
        ));
    }
    states
}

/// Reports each relationship endpoint of a kind TopoSpec owns that does not resolve (TS002).
fn endpoints(
    topology: &Topology,
    declared: &Declared<'_>,
    aliases: &BTreeMap<&str, AliasState<'_>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for r in &topology.relationships {
        for (field, end) in [("source", &r.source), ("target", &r.target)] {
            let id = end.id.as_str();
            let resolved = match end.kind {
                EndpointKind::System => declared.systems.contains(id) || aliases.contains_key(id),
                EndpointKind::Capability => declared.capabilities.contains(id),
                EndpointKind::Contract => declared.contracts.contains(id),
                EndpointKind::Component => false,
                EndpointKind::Authority | EndpointKind::Infrastructure | EndpointKind::Artifact => {
                    true
                }
            };
            if !resolved {
                let mut message = format!("{} `{id}` is not declared", end.kind);
                if end.kind == EndpointKind::Component {
                    message.push_str("; topospec/0.1 declares no components");
                }
                diagnostics.push(Diagnostic::new(
                    Code::Unresolved,
                    format!("$.relationships[{}].{field}", r.id),
                    message,
                ));
            }
        }
    }
}

/// Reports each reference of an exception or an approval that does not resolve (TS002, design
/// § 22 R31): an exception's policy, the system (or alias) or relationship of its scope and each
/// approval it references, and the exception an approval approves.
fn exception_references(
    topology: &Topology,
    declared: &Declared<'_>,
    aliases: &BTreeMap<&str, AliasState<'_>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut unresolved = |path: String, message: String| {
        diagnostics.push(Diagnostic::new(Code::Unresolved, path, message));
    };
    for e in &topology.exceptions {
        let path = format!("$.exceptions[{}]", e.id);
        if !declared.policies.contains(e.policy_id.as_str()) {
            unresolved(
                format!("{path}.policy_id"),
                format!("policy `{}` is not declared", e.policy_id),
            );
        }
        let id = e.scope.id.as_str();
        let scoped = match e.scope.kind {
            ExceptionScopeKind::System => declared.systems.contains(id) || aliases.contains_key(id),
            ExceptionScopeKind::Relationship => declared.relationships.contains(id),
        };
        if !scoped {
            unresolved(
                format!("{path}.scope"),
                format!("{} `{id}` is not declared", e.scope.kind),
            );
        }
        for approval in &e.approval {
            if !declared.approvals.contains(approval.as_str()) {
                unresolved(
                    format!("{path}.approval[{approval}]"),
                    format!("approval `{approval}` is not declared"),
                );
            }
        }
    }
    for a in &topology.approvals {
        if !declared.exceptions.contains(a.subject.id.as_str()) {
            unresolved(
                format!("$.approvals[{}].subject", a.id),
                format!("exception `{}` is not declared", a.subject.id),
            );
        }
    }
}
