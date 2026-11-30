//! Conformance: the comparison of the declared topology with its observations, and the verdict
//! of a run (design § 10.4, § 10.5).
//!
//! [`check`] runs what `topospec validate` runs, through [`policy::check`] (the built-in TS003 of
//! the build projection and the policies), and adds the comparison of declared and observed
//! dependencies (TS006) and of the evidence's coverage and freshness (TS017); a strict run also
//! checks the exceptions as `topospec validate --strict` does (TS015, [`approval`]). Every finding
//! has its rule, its § 9.2 code, its type, the subject a reader draws it on, the entities, expected
//! and observed values, the evidence it rests on and a fingerprint that holds no time and no input
//! order. The answer is the versioned document `topospec-check/1` ([`Report`]), described with the
//! rules of the comparison in `docs/conformance.md`. Missing observations never prove a
//! relationship absent: only evidence that covers a system completely does.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::approval::{self, Lack, TS015};
use crate::graph::{GraphPredicates, Projection, View};
use crate::model::{
    EdgeType, EndpointKind, ExceptionScopeKind, Relationship, RelationshipStatus, closed_enum,
};
use crate::observe::{Assertion, Attribution, Observation};
use crate::policy::{self, TS003, TS004, TS005};
use crate::project::{self, GraphDocument};
use crate::resolve::Resolved;

/// The format name of the answer.
pub const FORMAT: &str = "topospec-check/1";

/// The code of the comparison of declared and observed dependencies (§ 9.2: observed internal
/// dependencies declared): `unexpected-edge` and `missing-required-edge`.
pub const TS006: &str = "TS006";

/// The code of the evidence's coverage and freshness (§ 9.2: required observation coverage):
/// `unresolved-target`, `stale-evidence`, `freshness-unknown`, `missing-observation` and
/// `incomplete-coverage`.
pub const TS017: &str = "TS017";

/// The KPIs of `kpis/catalogue.yaml` a run computes, each in [`Report::kpis`], in byte order.
pub const COMPUTED_KPIS: &[&str] = &[
    "build_cycle_count",
    "duplicate_identity_count",
    "layer_violation_count",
    "unresolved_reference_count",
];

closed_enum! {
    /// The verdict of a run (§ 10.5). This version applies no exception to a finding (§ 9.4,
    /// § 10.4 step 6), so it never gives `PASS_WITH_EXCEPTIONS`.
    Verdict {
        Pass => "PASS",
        Fail => "FAIL",
        Unknown => "UNKNOWN",
        PassWithExceptions => "PASS_WITH_EXCEPTIONS",
    }
}

closed_enum! {
    /// What a finding is. The first three are the findings of the policies and of the built-in
    /// build check; the next two are the exception checks of a strict run (TS015); the last seven
    /// are the comparison's (§ 10.5).
    FindingType {
        BuildCycle => "build-cycle",
        LayerViolation => "layer-violation",
        ReachViolation => "reach-violation",
        ExpiredException => "expired-exception",
        UnapprovedException => "unapproved-exception",
        UnexpectedEdge => "unexpected-edge",
        MissingRequiredEdge => "missing-required-edge",
        UnresolvedTarget => "unresolved-target",
        StaleEvidence => "stale-evidence",
        FreshnessUnknown => "freshness-unknown",
        MissingObservation => "missing-observation",
        IncompleteCoverage => "incomplete-coverage",
    }
}

/// What the Cargo evidence of a run says about one repository binding of a system: the commit its
/// manifests were read at (`None` when they were not read), the repository's URL, whether the
/// read was complete (every manifest read, and no dependency unresolved, ambiguous or
/// unexamined), and the counts that make it incomplete, by name (`unread`, `unresolved`,
/// `ambiguous`, `unexamined`), only those above 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    pub system: String,
    pub source: Option<String>,
    pub revision: Option<String>,
    pub complete: bool,
    pub gaps: BTreeMap<String, usize>,
}

/// The evidence of a run: the observations of every file given, and the coverage the files
/// carry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Evidence {
    pub observations: Vec<Observation>,
    pub coverage: Vec<Coverage>,
}

/// One finding of a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// The policy that found it: a policy's ID, or the code of a built-in check (TS003, TS006,
    /// TS017).
    pub rule: String,
    /// The § 9.2 code.
    pub code: &'static str,
    #[serde(rename = "type")]
    pub finding_type: FindingType,
    /// Whether the finding fails the run: true for every violation, false for every warning.
    pub gate: bool,
    /// What a reader draws the finding on: a part ID of the projection `topospec-graph/1`, or
    /// one of its derived link IDs.
    pub subject: String,
    pub message: String,
    pub entities: Vec<String>,
    /// What the topology says.
    pub expected: String,
    /// What was found.
    pub observed: String,
    /// The IDs of the relationships or observations the finding rests on, in byte order.
    pub evidence: Vec<String>,
    /// `sha256:` and the digest of the rule, type, subject, entities, expected and observed
    /// values: no time, no evidence ID and no message.
    pub fingerprint: String,
}

/// The answer of a run, `topospec-check/1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub format: &'static str,
    /// The ecosystem's name, or its ID when it has none.
    pub ecosystem: String,
    pub verdict: Verdict,
    /// False only when there is a violation.
    pub valid: bool,
    /// The digest of the topology, as `topospec validate --digest` prints it.
    pub revision: String,
    /// The number of findings of each rule that ran, by rule.
    pub counts: BTreeMap<String, usize>,
    pub violations: Vec<Finding>,
    pub warnings: Vec<Finding>,
    /// The rules that did not run: the comparison's, when no observations are given.
    pub not_run: Vec<String>,
    /// The values of [`COMPUTED_KPIS`].
    pub kpis: BTreeMap<String, u64>,
}

impl Report {
    /// The exit code of the verdict (§ 12.2): 1 FAIL, 3 UNKNOWN, else 0.
    pub fn exit_code(&self) -> u8 {
        match self.verdict {
            Verdict::Fail => 1,
            Verdict::Unknown => 3,
            Verdict::Pass | Verdict::PassWithExceptions => 0,
        }
    }

    /// The JSON form: two-space indented, keys in the order of the record, a final newline.
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("a report serializes");
        text.push('\n');
        text
    }

    /// The text form: `verdict <verdict>`, `revision <digest>`, one line per violation and per
    /// warning, `<kind> <rule> <type> <subject>: <message>`, and `not run <rule>` per rule that did
    /// not run.
    pub fn to_text(&self) -> String {
        let mut out = format!("verdict {}\nrevision {}\n", self.verdict, self.revision);
        for (kind, findings) in [("violation", &self.violations), ("warning", &self.warnings)] {
            for f in findings {
                out.push_str(&format!(
                    "{kind} {} {} {}: {}\n",
                    f.rule, f.finding_type, f.subject, f.message
                ));
            }
        }
        for rule in &self.not_run {
            out.push_str(&format!("not run {rule}\n"));
        }
        out
    }
}

/// A finding before it is placed and fingerprinted.
struct Draft {
    rule: String,
    code: &'static str,
    finding_type: FindingType,
    enforced: bool,
    subject: String,
    message: String,
    entities: Vec<String>,
    expected: String,
    observed: String,
    evidence: Vec<String>,
}

impl Draft {
    fn finish(self) -> Finding {
        let key = serde_json::to_string(&(
            &self.rule,
            self.finding_type.as_str(),
            &self.subject,
            &self.entities,
            &self.expected,
            &self.observed,
        ))
        .expect("a key serializes");
        let mut fingerprint = String::from("sha256:");
        for byte in Sha256::digest(key.as_bytes()) {
            fingerprint.push_str(&format!("{byte:02x}"));
        }
        let mut evidence = self.evidence;
        evidence.sort();
        evidence.dedup();
        Finding {
            rule: self.rule,
            code: self.code,
            finding_type: self.finding_type,
            gate: self.enforced,
            subject: self.subject,
            message: self.message,
            entities: self.entities,
            expected: self.expected,
            observed: self.observed,
            evidence,
            fingerprint,
        }
    }
}

/// The relationships of `edges` whose both ends are among `members`.
fn within<'a>(edges: &[(&'a Relationship, String, String)], members: &[String]) -> Vec<&'a str> {
    edges
        .iter()
        .filter(|(_, s, t)| members.contains(s) && members.contains(t))
        .map(|(r, _, _)| r.id.as_str())
        .collect()
}

/// The smallest derived link ID, in byte order, of the relationships `ids`.
fn smallest_link(links: &BTreeMap<String, String>, ids: &[&str]) -> Option<String> {
    ids.iter().filter_map(|id| links.get(*id)).min().cloned()
}

/// The relationship IDs of `ids` as owned text.
fn owned(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

/// The findings of the built-in TS003 and of the policies, in the order [`policy::check`] gives
/// them, and the counts of their rules.
fn intent_findings(
    resolved: &Resolved,
    strict: bool,
    predicates: &dyn GraphPredicates,
    links: &BTreeMap<String, String>,
    counts: &mut BTreeMap<String, usize>,
) -> Vec<Draft> {
    let checked = policy::check(resolved, predicates);
    let mut drafts = Vec::new();
    counts.insert(TS003.to_string(), checked.cycles.len());
    let build = Projection::relationship_edges_by_provider(resolved, View::Build.edge_types());
    for cycle in &checked.cycles {
        let ids = within(&build, &cycle.members);
        let members = cycle.members.join(", ");
        drafts.push(Draft {
            rule: TS003.to_string(),
            code: TS003,
            finding_type: FindingType::BuildCycle,
            enforced: true,
            subject: smallest_link(links, &ids).unwrap_or_else(|| cycle.members[0].clone()),
            message: format!("a cycle in the build projection: {members}"),
            entities: cycle.members.clone(),
            expected: "no cycle in the build projection".to_string(),
            observed: format!("a cycle: {members}"),
            evidence: owned(&ids),
        });
    }
    for policy in &resolved.topology.policies {
        counts.insert(policy.id.clone(), 0);
    }
    for f in &checked.findings {
        *counts.entry(f.policy.clone()).or_default() += 1;
        let selected = resolved
            .topology
            .policies
            .iter()
            .find(|p| p.id == f.policy)
            .map(|p| p.select.edge_types.as_slice())
            .unwrap_or_default();
        let edges = Projection::relationship_edges_by_provider(resolved, selected);
        let nodes = &f.nodes;
        let first = nodes.first().cloned().unwrap_or_default();
        let (finding_type, ids, subject, entities, expected, observed) = match f.code {
            TS004 => {
                let ids: Vec<&str> = edges
                    .iter()
                    .filter(|(_, s, t)| nodes.get(..2) == Some(&[s.clone(), t.clone()][..]))
                    .map(|(r, _, _)| r.id.as_str())
                    .collect();
                let subject = smallest_link(links, &ids).unwrap_or(first);
                (
                    FindingType::LayerViolation,
                    ids,
                    subject,
                    nodes.clone(),
                    format!("a target layer that {} allows", f.policy),
                    nodes.join(" -> "),
                )
            }
            TS005 => {
                let hops: BTreeSet<(&String, &String)> =
                    nodes.iter().zip(nodes.iter().skip(1)).collect();
                let ids: Vec<&str> = edges
                    .iter()
                    .filter(|(_, s, t)| hops.contains(&(s, t)))
                    .map(|(r, _, _)| r.id.as_str())
                    .collect();
                let last = nodes.last().cloned().unwrap_or_default();
                (
                    FindingType::ReachViolation,
                    ids,
                    first.clone(),
                    vec![first, last],
                    format!("a reach that {} allows", f.policy),
                    policy::witness_text(nodes, f.omitted),
                )
            }
            _ => {
                let ids = within(&edges, nodes);
                let subject = smallest_link(links, &ids).unwrap_or(first);
                (
                    FindingType::BuildCycle,
                    ids,
                    subject,
                    nodes.clone(),
                    format!("no cycle in the projection {} selects", f.policy),
                    format!("a cycle: {}", nodes.join(", ")),
                )
            }
        };
        drafts.push(Draft {
            rule: f.policy.clone(),
            code: f.code,
            finding_type,
            enforced: f.enforced(strict),
            subject,
            message: f.message.clone(),
            entities,
            expected,
            observed,
            evidence: owned(&ids),
        });
    }
    drafts
}

/// The edge type a dependency assertion asserts, if it asserts one.
fn asserted(assertion: &Assertion) -> Option<(EdgeType, &str)> {
    match assertion {
        Assertion::Repository(_) => None,
        Assertion::BuildDependsOn(d) => Some((EdgeType::BuildDependsOn, d.target.as_str())),
        Assertion::TestDependsOn(d) => Some((EdgeType::TestDependsOn, d.target.as_str())),
    }
}

/// The comparison of `evidence` with `resolved` (TS006, TS017), sorted by code, rule and
/// message.
fn comparison(
    resolved: &Resolved,
    evidence: &Evidence,
    strict: bool,
    links: &BTreeMap<String, String>,
) -> Vec<Draft> {
    let topology = &resolved.topology;
    let systems: BTreeSet<&str> = topology.systems.iter().map(|s| s.id.as_str()).collect();
    let mut providers: BTreeMap<(EndpointKind, &str), &str> = BTreeMap::new();
    for system in &topology.systems {
        for c in &system.capabilities {
            providers.insert((EndpointKind::Capability, &c.id), &system.id);
        }
        for c in &system.contracts {
            providers.insert((EndpointKind::Contract, &c.id), &system.id);
        }
    }
    let system_of = |kind: EndpointKind, id: &str| -> Option<String> {
        let found = match kind {
            EndpointKind::System => resolved
                .aliases
                .get(id)
                .map(String::as_str)
                .or_else(|| systems.get(id).copied()),
            kind => providers.get(&(kind, id)).copied(),
        };
        found.map(str::to_string)
    };

    // The head of each repository: the revision of its newest repository observation.
    let mut heads: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
    for o in &evidence.observations {
        if let Assertion::Repository(_) = o.assertion {
            let seen = (o.observed_at.as_str(), o.revision.as_str());
            let head = heads.entry(o.source.as_str()).or_insert(seen);
            *head = (*head).max(seen);
        }
    }
    /// How evidence of a repository at a revision stands against the repository's head.
    #[derive(PartialEq)]
    enum Freshness {
        AtHead,
        Stale,
        Unknown,
    }
    let freshness = |source: Option<&str>, revision: &str| -> Freshness {
        match source.and_then(|source| heads.get(source)) {
            None => Freshness::Unknown,
            Some(&(_, head)) if head == revision => Freshness::AtHead,
            Some(_) => Freshness::Stale,
        }
    };

    let mut stale: BTreeMap<(String, String, String), Vec<String>> = BTreeMap::new();
    let mut unknown: BTreeMap<(String, String, String), Vec<String>> = BTreeMap::new();
    let mut unresolved: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let mut observed_systems: BTreeSet<String> = BTreeSet::new();
    let mut observed: BTreeMap<(EdgeType, String, String), Vec<String>> = BTreeMap::new();
    for o in &evidence.observations {
        let subject = system_of(o.subject.kind, &o.subject.id);
        let label = subject
            .clone()
            .unwrap_or_else(|| format!("{} {}", o.subject.kind, o.subject.id));
        match freshness(Some(&o.source), &o.revision) {
            Freshness::AtHead => {}
            Freshness::Stale => {
                stale
                    .entry((label, o.source.clone(), o.revision.clone()))
                    .or_default()
                    .push(o.id.clone());
                continue;
            }
            Freshness::Unknown => {
                unknown
                    .entry((label, o.source.clone(), o.revision.clone()))
                    .or_default()
                    .push(o.id.clone());
                continue;
            }
        }
        if o.attribution != Attribution::Exact {
            continue;
        }
        let Some(subject) = subject else {
            unresolved
                .entry((label, o.subject.id.clone()))
                .or_default()
                .push(o.id.clone());
            continue;
        };
        // Repository metadata says nothing of a system's dependencies: it fixes the head of its
        // repository and makes no system observed (R23 (9)).
        let Some((edge_type, target)) = asserted(&o.assertion) else {
            continue;
        };
        observed_systems.insert(subject.clone());
        match system_of(EndpointKind::System, target) {
            None => unresolved
                .entry((subject, target.to_string()))
                .or_default()
                .push(o.id.clone()),
            Some(target) if target == subject => {}
            Some(target) => observed
                .entry((edge_type, subject, target))
                .or_default()
                .push(o.id.clone()),
        }
    }

    // Whether each system's manifests were read whole at their head, and the counts of what was
    // not, summed over its coverage entries at their heads.
    let mut complete: BTreeMap<String, bool> = BTreeMap::new();
    let mut gaps: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for c in &evidence.coverage {
        let Some(system) = system_of(EndpointKind::System, &c.system) else {
            continue;
        };
        let fresh = match &c.revision {
            Some(revision) => match freshness(c.source.as_deref(), revision) {
                Freshness::AtHead => true,
                Freshness::Stale => {
                    let source = c.source.clone().unwrap_or_default();
                    stale
                        .entry((system.clone(), source, revision.clone()))
                        .or_default();
                    false
                }
                Freshness::Unknown => {
                    let source = c.source.clone().unwrap_or_else(|| "no repository".into());
                    unknown
                        .entry((system.clone(), source, revision.clone()))
                        .or_default();
                    false
                }
            },
            None => false,
        };
        if fresh {
            observed_systems.insert(system.clone());
            let counts = gaps.entry(system.clone()).or_default();
            for (name, n) in &c.gaps {
                *counts.entry(name.clone()).or_default() += n;
            }
        }
        let whole = complete.entry(system).or_insert(true);
        *whole &= fresh && c.complete;
    }

    let mut drafts = Vec::new();
    for ((subject, source, revision), ids) in unknown {
        drafts.push(Draft {
            rule: TS017.to_string(),
            code: TS017,
            finding_type: FindingType::FreshnessUnknown,
            enforced: false,
            message: format!(
                "{subject}: evidence of {source} read at {revision}, and no repository observation gives its head; it proves nothing"
            ),
            entities: vec![subject.clone()],
            subject,
            expected: format!("a repository observation of {source}"),
            observed: format!("evidence of {source} at {revision}, head unknown"),
            evidence: ids,
        });
    }
    for ((subject, source, revision), ids) in stale {
        let head = heads[source.as_str()].1;
        drafts.push(Draft {
            rule: TS017.to_string(),
            code: TS017,
            finding_type: FindingType::StaleEvidence,
            enforced: false,
            message: format!(
                "{subject}: evidence of {source} read at {revision}, not at its head {head}; it proves nothing"
            ),
            entities: vec![subject.clone()],
            subject,
            expected: format!("evidence of {source} at {head}"),
            observed: format!("evidence of {source} at {revision}"),
            evidence: ids,
        });
    }
    for ((subject, target), ids) in unresolved {
        drafts.push(Draft {
            rule: TS017.to_string(),
            code: TS017,
            finding_type: FindingType::UnresolvedTarget,
            enforced: false,
            message: format!(
                "{subject}: an observation names {target}, which the topology does not declare; it is not judged"
            ),
            subject,
            entities: vec![target.clone()],
            expected: "a declared system".to_string(),
            observed: target,
            evidence: ids,
        });
    }

    let dependency_types = [EdgeType::BuildDependsOn, EdgeType::TestDependsOn];
    let mut declared: BTreeMap<(EdgeType, String, String), Vec<&Relationship>> = BTreeMap::new();
    for (r, s, t) in Projection::relationship_edges_by_provider(resolved, &dependency_types) {
        if s != t && systems.contains(s.as_str()) && systems.contains(t.as_str()) {
            declared.entry((r.edge_type, s, t)).or_default().push(r);
        }
    }
    let proposed = |r: &&Relationship| r.status == Some(RelationshipStatus::Proposed);
    for ((edge_type, s, t), ids) in observed.iter() {
        let rels = declared
            .get(&(*edge_type, s.clone(), t.clone()))
            .map(Vec::as_slice)
            .unwrap_or_default();
        if rels.iter().any(|r| !strict || !proposed(r)) {
            continue;
        }
        let (expected, why) = if rels.is_empty() {
            (
                format!("no {edge_type} from {s} to {t}"),
                "no relationship declares it".to_string(),
            )
        } else {
            let names: Vec<&str> = rels.iter().map(|r| r.id.as_str()).collect();
            (
                format!("{edge_type} from {s} to {t} proposed"),
                format!(
                    "only the proposed {} declares it, which authorizes nothing in strict mode",
                    names.join(", ")
                ),
            )
        };
        drafts.push(Draft {
            rule: TS006.to_string(),
            code: TS006,
            finding_type: FindingType::UnexpectedEdge,
            enforced: true,
            subject: s.clone(),
            message: format!("{s} has a {edge_type} on {t} in its manifests; {why}"),
            entities: vec![s.clone(), t.clone()],
            expected,
            observed: format!("{s}->{t}:{edge_type}"),
            evidence: ids.clone(),
        });
    }
    for ((edge_type, s, t), rels) in &declared {
        let required: Vec<&str> = rels
            .iter()
            .filter(|r| !proposed(r))
            .map(|r| r.id.as_str())
            .collect();
        if required.is_empty()
            || observed.contains_key(&(*edge_type, s.clone(), t.clone()))
            || !observed_systems.contains(s)
        {
            continue;
        }
        let link = smallest_link(links, &required).unwrap_or_else(|| s.clone());
        let whole = complete.get(s) == Some(&true);
        let (rule, code, finding_type, message, observed) = if whole {
            (
                TS006,
                TS006,
                FindingType::MissingRequiredEdge,
                format!(
                    "{s} has no {edge_type} on {t} in its manifests, which were read whole; {} declares it",
                    required.join(", ")
                ),
                format!("no {edge_type} from {s} to {t} in the whole evidence of {s}"),
            )
        } else {
            (
                TS017,
                TS017,
                FindingType::MissingObservation,
                format!(
                    "no observation shows {s} {edge_type} {t}, and the evidence of {s} is not whole, so its absence is not known"
                ),
                format!("no observation, and the evidence of {s} is not whole"),
            )
        };
        drafts.push(Draft {
            rule: rule.to_string(),
            code,
            finding_type,
            enforced: whole,
            subject: link,
            message,
            entities: vec![s.clone(), t.clone()],
            expected: format!("{s}->{t}:{edge_type}"),
            observed,
            evidence: owned(&required),
        });
    }
    for system in &systems {
        if !observed_systems.contains(*system) {
            drafts.push(Draft {
                rule: TS017.to_string(),
                code: TS017,
                finding_type: FindingType::MissingObservation,
                enforced: false,
                subject: system.to_string(),
                message: format!(
                    "{system} has no evidence of its dependencies: no coverage entry at its head and no dependency observation"
                ),
                entities: vec![system.to_string()],
                expected: format!(
                    "a coverage entry of {system} at its head, or a dependency observation of {system}"
                ),
                observed: "none".to_string(),
                evidence: Vec::new(),
            });
            continue;
        }
        if complete.get(*system) == Some(&true) {
            continue;
        }
        let observed = match (complete.contains_key(*system), gaps.get(*system)) {
            (false, _) => "no coverage entry".to_string(),
            (true, None) => "no coverage entry at its head".to_string(),
            (true, Some(counts)) if counts.is_empty() => {
                "a coverage entry not read whole at its head".to_string()
            }
            (true, Some(counts)) => counts
                .iter()
                .map(|(name, n)| format!("{name} {n}"))
                .collect::<Vec<_>>()
                .join(", "),
        };
        drafts.push(Draft {
            rule: TS017.to_string(),
            code: TS017,
            finding_type: FindingType::IncompleteCoverage,
            enforced: false,
            subject: system.to_string(),
            message: format!(
                "{system}: its evidence is not whole ({observed}); a dependency behind it is not seen, so no finding is no proof"
            ),
            entities: vec![system.to_string()],
            expected: format!("the whole evidence of {system} at its head"),
            observed,
            evidence: Vec::new(),
        });
    }
    drafts.sort_by(|a, b| (a.code, &a.rule, &a.message).cmp(&(b.code, &b.rule, &b.message)));
    drafts
}

/// The TS015 findings of [`approval::exception_findings`] at `now`, each a violation of the rule
/// `TS015` drawn on the system of the exception's scope or on the link of the relationship of its
/// scope, in the order `topospec validate` prints them.
fn exception_findings(
    resolved: &Resolved,
    now: i64,
    links: &BTreeMap<String, String>,
) -> Vec<Draft> {
    approval::exception_findings(resolved, now)
        .into_iter()
        .filter_map(|found| {
            let exception = resolved
                .topology
                .exceptions
                .iter()
                .find(|e| e.id == found.exception)?;
            let entities = approval::affected_by(resolved, exception);
            let subject = match exception.scope.kind {
                ExceptionScopeKind::System => entities.first().cloned(),
                ExceptionScopeKind::Relationship => links.get(&exception.scope.id).cloned(),
            }
            .unwrap_or_else(|| exception.scope.id.clone());
            let (finding_type, expected, observed) = match found.lack {
                Lack::Expired => (
                    FindingType::ExpiredException,
                    "an expiry after the time of the run".to_string(),
                    format!("expired at {}", exception.expiry),
                ),
                Lack::Approval { owner, digest } => (
                    FindingType::UnapprovedException,
                    format!("an approval by {owner} at the exception's digest {digest}"),
                    "no such approval".to_string(),
                ),
            };
            Some(Draft {
                rule: TS015.to_string(),
                code: TS015,
                finding_type,
                enforced: true,
                subject,
                message: found.finding.message,
                entities,
                expected,
                observed,
                evidence: vec![exception.id.clone()],
            })
        })
        .collect()
}

/// Checks `resolved` and, when given, compares it with `evidence`; `strict` makes every `error`
/// finding of a policy enforced, lets a `proposed` relationship authorize nothing (§ 8) and
/// checks each exception at `now`, seconds since 1970-01-01T00:00:00Z, as `topospec validate
/// --strict` does (TS015, a violation each; § 9.4). The core reads no clock: the command passes
/// it, and it is read only with `strict`. Each graph predicate is found through `predicates`.
pub fn check(
    resolved: &Resolved,
    evidence: Option<&Evidence>,
    strict: bool,
    predicates: &dyn GraphPredicates,
    now: i64,
) -> Report {
    let links = GraphDocument::project(resolved).link_ids();
    let mut counts = BTreeMap::new();
    let mut drafts = intent_findings(resolved, strict, predicates, &links, &mut counts);
    if strict && !resolved.topology.exceptions.is_empty() {
        let found = exception_findings(resolved, now, &links);
        counts.insert(TS015.to_string(), found.len());
        drafts.extend(found);
    }
    let mut not_run = Vec::new();
    match evidence {
        Some(evidence) => {
            counts.insert(TS006.to_string(), 0);
            counts.insert(TS017.to_string(), 0);
            for draft in comparison(resolved, evidence, strict, &links) {
                *counts.entry(draft.rule.clone()).or_default() += 1;
                drafts.push(draft);
            }
        }
        None => not_run.extend([TS006.to_string(), TS017.to_string()]),
    }
    let failed = drafts.iter().any(|d| d.enforced);
    let unknown = !not_run.is_empty() || drafts.iter().any(|d| d.code == TS017);
    let verdict = if failed {
        Verdict::Fail
    } else if unknown {
        Verdict::Unknown
    } else {
        Verdict::Pass
    };
    // A KPI that counts the findings of a code counts every finding of the answer with that code:
    // TS003 the built-in check's and the `graph: acyclic` policies' (R23 (11)), TS004 the
    // policies'.
    let findings_of = |code: &str| drafts.iter().filter(|d| d.code == code).count();
    let kpis: BTreeMap<String, u64> = [
        ("build_cycle_count", findings_of(TS003)),
        ("duplicate_identity_count", 0),
        ("layer_violation_count", findings_of(TS004)),
        ("unresolved_reference_count", 0),
    ]
    .into_iter()
    .map(|(id, value)| (id.to_string(), value as u64))
    .collect();
    let (violations, warnings): (Vec<Draft>, Vec<Draft>) =
        drafts.into_iter().partition(|d| d.enforced);
    let topology = &resolved.topology;
    Report {
        format: FORMAT,
        ecosystem: topology
            .ecosystem
            .name
            .clone()
            .unwrap_or_else(|| topology.ecosystem.id.clone()),
        verdict,
        valid: violations.is_empty(),
        revision: topology.digest(),
        counts,
        violations: violations.into_iter().map(Draft::finish).collect(),
        warnings: warnings.into_iter().map(Draft::finish).collect(),
        not_run,
        kpis,
    }
}

/// The `source.digest` of a `topospec-graph/1` projection; refused when the text is no such
/// projection.
pub fn projection_digest(text: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    struct Head {
        format: String,
        source: Source,
    }
    #[derive(Deserialize)]
    struct Source {
        digest: String,
    }
    let head: Head = serde_yaml_ng::from_str(text)
        .map_err(|error| format!("the projection is not a {}: {error}", project::FORMAT))?;
    if head.format != project::FORMAT {
        return Err(format!(
            "the projection's format is {:?}, not {}",
            head.format,
            project::FORMAT
        ));
    }
    Ok(head.source.digest)
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}: {}",
            self.rule, self.finding_type, self.subject, self.message
        )
    }
}
