//! The lifecycle of a system and its assessments, checked against what its ecosystem declares
//! (design § 6.3, § 11.1, § 22 R30; `docs/format.md` "Declared lifecycle").
//!
//! An ecosystem may declare its own system lifecycle (states and transitions) and the
//! assessments its systems record (a name and its readings). Where it declares no lifecycle, the
//! six states of § 6.3 and the transitions of § 11.1 apply. [`check`] finds each system in a
//! state the lifecycle does not hold (`TS-LIFECYCLE-STATE`) and each assessment whose name
//! (`TS-ASSESSMENT-NAME`) or reading (`TS-ASSESSMENT-READING`) the ecosystem does not declare;
//! [`undeclared_transition`] finds a move of a change that takes no transition of the lifecycle
//! (`TS-LIFECYCLE-TRANSITION`). Each is an enforced violation: the run exits 1 (§ 12.2).

use std::fmt;

use crate::model::{Ecosystem, Lifecycle, write_escaped};
use crate::resolve::Resolved;

/// The code of a system in a state the lifecycle does not hold.
pub const TS_LIFECYCLE_STATE: &str = "TS-LIFECYCLE-STATE";
/// The code of a change that moves a system along a transition the lifecycle does not list.
pub const TS_LIFECYCLE_TRANSITION: &str = "TS-LIFECYCLE-TRANSITION";
/// The code of an assessment whose name the ecosystem does not declare.
pub const TS_ASSESSMENT_NAME: &str = "TS-ASSESSMENT-NAME";
/// The code of an assessment whose reading the ecosystem does not declare for its name.
pub const TS_ASSESSMENT_READING: &str = "TS-ASSESSMENT-READING";

/// The transitions of § 11.1 between the six default states, `(from, to)`.
pub const DEFAULT_TRANSITIONS: &[(Lifecycle, Lifecycle)] = &[
    (Lifecycle::Experimental, Lifecycle::Incubating),
    (Lifecycle::Incubating, Lifecycle::Validated),
    (Lifecycle::Validated, Lifecycle::Graduated),
    (Lifecycle::Experimental, Lifecycle::Retired),
    (Lifecycle::Incubating, Lifecycle::Deprecated),
    (Lifecycle::Validated, Lifecycle::Deprecated),
    (Lifecycle::Graduated, Lifecycle::Deprecated),
    (Lifecycle::Deprecated, Lifecycle::Retired),
    (Lifecycle::Validated, Lifecycle::Incubating),
];

/// One finding: `<code> <path>: <message>`, escaped as a diagnostic is, so it is one line.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ", self.code)?;
        write_escaped(f, &self.path)?;
        f.write_str(": ")?;
        write_escaped(f, &self.message)
    }
}

/// The state names of `ecosystem`'s lifecycle: the declared ones, else the six default states.
pub fn states(ecosystem: &Ecosystem) -> Vec<&str> {
    match &ecosystem.system_lifecycle {
        Some(declared) => declared.states.iter().map(|s| s.name.as_str()).collect(),
        None => Lifecycle::ALL.iter().map(|s| s.as_str()).collect(),
    }
}

/// Whether `ecosystem`'s lifecycle lists the transition from `from` to `to`.
pub fn is_transition(ecosystem: &Ecosystem, from: &str, to: &str) -> bool {
    match &ecosystem.system_lifecycle {
        Some(declared) => declared
            .transitions
            .iter()
            .any(|t| t.from == from && t.to == to),
        None => DEFAULT_TRANSITIONS
            .iter()
            .any(|(f, t)| f.as_str() == from && t.as_str() == to),
    }
}

/// Where the lifecycle in a message comes from.
fn source(ecosystem: &Ecosystem) -> &'static str {
    if ecosystem.system_lifecycle.is_some() {
        "the ecosystem's system_lifecycle"
    } else {
        "the six default states of design § 6.3 (the ecosystem declares no system_lifecycle)"
    }
}

/// Every system of `resolved` in a state its ecosystem's lifecycle does not hold, and every
/// assessment whose name or reading the ecosystem does not declare, sorted by code, path and
/// message. A system declared in a system file is named by that file
/// (`$.system_files[<name>].systems[<id>]`).
pub fn check(resolved: &Resolved) -> Vec<Finding> {
    let ecosystem = &resolved.topology.ecosystem;
    let states = states(ecosystem);
    let mut findings = Vec::new();
    for system in &resolved.topology.systems {
        let at = resolved.system_path(&system.id);
        if !states.contains(&system.lifecycle.as_str()) {
            findings.push(Finding {
                code: TS_LIFECYCLE_STATE,
                path: format!("{at}.lifecycle"),
                message: format!(
                    "system `{}` is in the state `{}`, which is not a state of {}: {}",
                    system.id,
                    system.lifecycle,
                    source(ecosystem),
                    states.join(", ")
                ),
            });
        }
        for assessment in &system.assessments {
            let path = format!("{at}.assessments[{}]", assessment.name);
            match ecosystem
                .assessments
                .iter()
                .find(|kind| kind.name == assessment.name)
            {
                None => findings.push(Finding {
                    code: TS_ASSESSMENT_NAME,
                    path: format!("{path}.name"),
                    message: format!(
                        "the ecosystem declares no assessment `{}`; it declares: {}",
                        assessment.name,
                        names(ecosystem.assessments.iter().map(|k| k.name.as_str()))
                    ),
                }),
                Some(kind) if !kind.readings.contains(&assessment.reading) => {
                    findings.push(Finding {
                        code: TS_ASSESSMENT_READING,
                        path: format!("{path}.reading"),
                        message: format!(
                            "`{}` is not a reading the ecosystem declares for the assessment `{}`: {}",
                            assessment.reading,
                            kind.name,
                            names(kind.readings.iter().map(String::as_str))
                        ),
                    })
                }
                Some(_) => {}
            }
        }
    }
    findings.sort();
    findings
}

/// The finding for a change's operation at `path` that moves `system` from `from` to `to`, when
/// `ecosystem`'s lifecycle lists no such transition.
pub fn undeclared_transition(
    ecosystem: &Ecosystem,
    path: &str,
    system: &str,
    from: &str,
    to: &str,
) -> Option<Finding> {
    (!is_transition(ecosystem, from, to)).then(|| Finding {
        code: TS_LIFECYCLE_TRANSITION,
        path: format!("{path}.to"),
        message: format!(
            "system `{system}` moves from `{from}` to `{to}`, a transition {} does not list",
            if ecosystem.system_lifecycle.is_some() {
                "the ecosystem's system_lifecycle"
            } else {
                "design § 11.1 (the ecosystem declares no system_lifecycle)"
            }
        ),
    })
}

/// The names joined by `, `, or `none`.
fn names<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<&str> = names.collect();
    if names.is_empty() {
        "none".to_string()
    } else {
        names.join(", ")
    }
}
