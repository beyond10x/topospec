//! Approvals, and who an ecosystem requires to approve which decision (design § 9.4, § 11, § 14,
//! § 20 item 8, § 22 R31; `docs/policy.md` "Exceptions and approvals", `docs/change.md`
//! "Approvals").
//!
//! An approval is a record: an owner approves a subject (an exception, the transitions of a
//! change or its other operations) at the digest of that subject, at a time. An ecosystem's
//! approval rules name, per subject kind, the approvers required: the owner of each system the
//! decision affects (`owner_of_each_affected_system`), or a named owner. [`exceptions`] finds each
//! exception that lacks an approval its rule requires or has expired (TS015); [`change`] finds
//! each operation of a change that lacks one (TS013). The rule is each ecosystem's data; an
//! ecosystem without a rule for a kind requires no approval of it. An approval binds to the
//! subject as written: [`exception_digest`] and [`change_digest`] are the revisions it must name,
//! so editing the subject takes its approvals away.

use std::collections::BTreeSet;

use sha2::{Digest, Sha256};

use crate::change::{Change, Operation};
use crate::lifecycle::Finding;
use crate::model::{
    Approval, ApprovalSubject, ApprovalSubjectKind, Approver, EndpointKind, Exception,
    ExceptionScopeKind, write_canonical,
};
use crate::resolve::Resolved;

/// The code of a lifecycle transition, or another operation of a change, that lacks the approval
/// its rule requires (§ 9.2 TS013: lifecycle transitions authorized).
pub const TS013: &str = "TS013";
/// The code of an exception that lacks the approval its rule requires, or has expired (§ 9.2
/// TS015: exceptions authorized and unexpired).
pub const TS015: &str = "TS015";

/// Seconds since 1970-01-01T00:00:00Z of a time written `YYYY-MM-DDTHH:MM:SSZ` (UTC, no fraction,
/// no other offset), or `None` when the text is not such a time.
pub fn parse_time(text: &str) -> Option<i64> {
    let b = text.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return None;
    }
    let number = |from: usize, to: usize| -> Option<i64> {
        let digits = &text[from..to];
        digits
            .bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| digits.parse().ok())
            .flatten()
    };
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if day < 1 || day > days_in_month || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    // Days from the civil date (H. Hinnant's algorithm), in the proleptic Gregorian calendar.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}

/// `sha256:` and the lowercase hex SHA-256 of the canonical JSON of `value`: object keys in byte
/// order, no white space, as the topology's digest is written.
fn digest_of(value: &serde_json::Value) -> String {
    let mut text = String::new();
    write_canonical(value, &mut text);
    let mut out = String::from("sha256:");
    for byte in Sha256::digest(text.as_bytes()) {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// The revision an approval of `exception` names: the digest of the exception's fields as
/// written, without its `approval` list (`id`, `policy_id`, `scope` with its `kind` and `id`,
/// `rationale`, `created_revision`, `expiry`). Editing any of them, the expiry among them, takes
/// every approval of the exception away; adding an approval to the list does not.
pub fn exception_digest(exception: &Exception) -> String {
    let mut value = serde_json::to_value(exception).expect("an exception serializes");
    if let Some(fields) = value.as_object_mut() {
        fields.remove("approval");
    }
    digest_of(&value)
}

/// The revision an approval of `change` names, for its transitions and its other operations
/// alike: the digest of the change without its approvals, `{id, base_revision, actor,
/// operations}`, each operation `{op: relocate, system, from, to}` or `{op: transition, system,
/// to}` with its values as written, the operations in their order. Editing the change, its order
/// among it, takes every approval of it away.
pub fn change_digest(change: &Change) -> String {
    let operations: Vec<serde_json::Value> = change
        .operations
        .iter()
        .map(|operation| match operation {
            Operation::Relocate(r) => serde_json::json!({
                "op": "relocate",
                "system": r.system,
                "from": r.from,
                "to": r.to,
            }),
            Operation::Transition(t) => serde_json::json!({
                "op": "transition",
                "system": t.system,
                "to": t.to,
            }),
        })
        .collect();
    digest_of(&serde_json::json!({
        "id": change.id,
        "base_revision": change.base_revision,
        "actor": change.actor,
        "operations": operations,
    }))
}

/// One owner a rule requires, and why: the systems it owns that the decision affects (empty for
/// an owner the rule names).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Required {
    owner: String,
    systems: Vec<String>,
}

/// The owners the ecosystem's rule for `kind` requires for a decision that affects `affected`,
/// each once, in byte order; none when the ecosystem has no rule for `kind`.
fn required(resolved: &Resolved, kind: ApprovalSubjectKind, affected: &[String]) -> Vec<Required> {
    let Some(rule) = resolved
        .topology
        .ecosystem
        .approval_rules
        .iter()
        .find(|rule| rule.subject == kind)
    else {
        return Vec::new();
    };
    let mut owners: std::collections::BTreeMap<String, BTreeSet<String>> = Default::default();
    for approver in &rule.approvers {
        match approver {
            Approver::Role { .. } => {
                for id in affected {
                    if let Some(system) = resolved.topology.systems.iter().find(|s| &s.id == id) {
                        owners
                            .entry(system.owner.clone())
                            .or_default()
                            .insert(id.clone());
                    }
                }
            }
            Approver::Owner { owner } => {
                owners.entry(owner.clone()).or_default();
            }
        }
    }
    owners
        .into_iter()
        .map(|(owner, systems)| Required {
            owner,
            systems: systems.into_iter().collect(),
        })
        .collect()
}

/// Who `required` is, in a message: ``o`, the owner of `a`, `b`,` or ``o`, whom the rule names,`.
fn who(required: &Required) -> String {
    if required.systems.is_empty() {
        format!("`{}`, whom the rule names,", required.owner)
    } else {
        let systems: Vec<String> = required.systems.iter().map(|s| format!("`{s}`")).collect();
        format!("`{}`, the owner of {},", required.owner, systems.join(", "))
    }
}

/// The system an ID or alias names, if the topology declares it.
fn system_of(resolved: &Resolved, id: &str) -> Option<String> {
    let id = resolved.aliases.get(id).map_or(id, String::as_str);
    resolved
        .topology
        .systems
        .iter()
        .any(|s| s.id == id)
        .then(|| id.to_string())
}

/// The system an endpoint stands for: a system (or an alias of one), or the provider of a
/// capability or a contract; none for an endpoint another specification owns.
fn endpoint_system(resolved: &Resolved, kind: EndpointKind, id: &str) -> Option<String> {
    match kind {
        EndpointKind::System => system_of(resolved, id),
        EndpointKind::Capability => resolved
            .topology
            .systems
            .iter()
            .find(|s| s.capabilities.iter().any(|c| c.id == id))
            .map(|s| s.id.clone()),
        EndpointKind::Contract => resolved
            .topology
            .systems
            .iter()
            .find(|s| s.contracts.iter().any(|c| c.id == id))
            .map(|s| s.id.clone()),
        _ => None,
    }
}

/// The systems an exception affects, in byte order: the system of its scope, or the systems at
/// the two ends of the relationship of its scope.
pub fn affected_by(resolved: &Resolved, exception: &Exception) -> Vec<String> {
    let mut systems = BTreeSet::new();
    match exception.scope.kind {
        ExceptionScopeKind::System => systems.extend(system_of(resolved, &exception.scope.id)),
        ExceptionScopeKind::Relationship => {
            if let Some(r) = resolved
                .topology
                .relationships
                .iter()
                .find(|r| r.id == exception.scope.id)
            {
                for end in [&r.source, &r.target] {
                    systems.extend(endpoint_system(resolved, end.kind, &end.id));
                }
            }
        }
    }
    systems.into_iter().collect()
}

/// The approvers of `approvals` that approve `subject` at `revision`, given at or before `by`
/// (seconds since 1970-01-01T00:00:00Z).
fn approvers<'a>(
    approvals: impl Iterator<Item = &'a Approval>,
    subject: &ApprovalSubject,
    revision: &str,
    by: i64,
) -> BTreeSet<&'a str> {
    approvals
        .filter(|a| {
            &a.subject == subject
                && a.revision == revision
                && parse_time(&a.approved_at).is_some_and(|at| at <= by)
        })
        .map(|a| a.approver.as_str())
        .collect()
}

/// What a TS015 finding says is missing of an exception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lack {
    /// It has expired: its `expiry` is not after the time of the run.
    Expired,
    /// No approval by `owner` counts; `digest` is the revision one must name.
    Approval { owner: String, digest: String },
}

/// One TS015 finding of an exception: the exception, what it lacks, and the line `topospec
/// validate` prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionFinding {
    pub exception: String,
    pub lack: Lack,
    pub finding: Finding,
}

/// Every TS015 finding of the exceptions of `resolved` at `now` (seconds since
/// 1970-01-01T00:00:00Z), sorted by code, path and message: each exception that has expired, and
/// each approval its rule requires that it does not reference. An approval counts when the
/// exception references it, it is by the owner, its subject is the exception, its revision is
/// [`exception_digest`], and it was given at or before `now` and at or before the expiry.
pub fn exception_findings(resolved: &Resolved, now: i64) -> Vec<ExceptionFinding> {
    let mut findings = Vec::new();
    for exception in &resolved.topology.exceptions {
        let at = format!("$.exceptions[{}]", exception.id);
        let expiry = parse_time(&exception.expiry);
        if expiry.is_some_and(|expiry| expiry <= now) {
            findings.push(ExceptionFinding {
                exception: exception.id.clone(),
                lack: Lack::Expired,
                finding: Finding {
                    code: TS015,
                    path: format!("{at}.expiry"),
                    message: format!(
                        "exception `{}` expired at {}; an expired exception fails strict validation (design § 9.4)",
                        exception.id, exception.expiry
                    ),
                },
            });
        }
        let referenced = resolved
            .topology
            .approvals
            .iter()
            .filter(|a| exception.approval.contains(&a.id));
        let subject = ApprovalSubject {
            kind: ApprovalSubjectKind::Exception,
            id: exception.id.clone(),
        };
        let digest = exception_digest(exception);
        let by = expiry.map_or(now, |expiry| expiry.min(now));
        let given = approvers(referenced, &subject, &digest, by);
        let affected = affected_by(resolved, exception);
        for required in required(resolved, ApprovalSubjectKind::Exception, &affected) {
            if given.contains(required.owner.as_str()) {
                continue;
            }
            findings.push(ExceptionFinding {
                exception: exception.id.clone(),
                finding: Finding {
                    code: TS015,
                    path: format!("{at}.approval"),
                    message: format!(
                        "exception `{}` has no approval by {} whose subject is `{{kind: exception, id: {}}}` and revision the exception's digest `{digest}`, given by the time of the run and by its expiry; the ecosystem's approval rule for exceptions requires one",
                        exception.id,
                        who(&required),
                        exception.id,
                    ),
                },
                lack: Lack::Approval {
                    owner: required.owner,
                    digest: digest.clone(),
                },
            });
        }
    }
    findings.sort_by(|a, b| a.finding.cmp(&b.finding));
    findings
}

/// The TS015 lines of [`exception_findings`], in its order.
pub fn exceptions(resolved: &Resolved, now: i64) -> Vec<Finding> {
    exception_findings(resolved, now)
        .into_iter()
        .map(|f| f.finding)
        .collect()
}

/// Every operation of `change` that lacks an approval the rule of `resolved`'s ecosystem for its
/// kind requires: an approval held in the change, of the change's ID and the operation's kind
/// (`transition` for a transition, `change` for a relocation), at the change's digest
/// ([`change_digest`]), given at or before `now` (seconds since 1970-01-01T00:00:00Z), by each
/// owner the rule names for the system the operation moves. In order of operation, then owner.
/// `resolved` is the topology the change applies to, so the owner is the one at the base.
pub fn change(resolved: &Resolved, change: &Change, now: i64) -> Vec<Finding> {
    let mut findings = Vec::new();
    let digest = change_digest(change);
    for (index, operation) in change.operations.iter().enumerate() {
        let (kind, system, what) = match operation {
            Operation::Transition(t) => (ApprovalSubjectKind::Transition, &t.system, "transition"),
            Operation::Relocate(r) => (ApprovalSubjectKind::Change, &r.system, "relocation"),
        };
        let affected: Vec<String> = system_of(resolved, system).into_iter().collect();
        let subject = ApprovalSubject {
            kind,
            id: change.id.clone(),
        };
        let given = approvers(change.approvals.iter(), &subject, &digest, now);
        for required in required(resolved, kind, &affected) {
            if given.contains(required.owner.as_str()) {
                continue;
            }
            findings.push(Finding {
                code: TS013,
                path: format!("$.change.operations[{index}]"),
                message: format!(
                    "the {what} of system `{}` has no approval by {} whose subject is `{{kind: {kind}, id: {}}}` and revision the change's digest `{digest}`, given by the time of the run; the ecosystem's approval rule for {kind}s requires one",
                    affected.first().map_or(system.as_str(), String::as_str),
                    who(&required),
                    change.id,
                ),
            });
        }
    }
    findings
}
