//! Adversary cases for story `audit-once` (design § 22 R29): the assertions the test step runs on
//! the committed mutation report of each group, held to the exit statuses `ess verify conform
//! mutate --help` documents. ess exits 3, not 0, when "no mutant survived and at least one was
//! unwitnessed or inconclusive"; an audit ess itself does not pass must not pass the test step
//! either.

use serde_json::{Value, json};

use crate::mutation_audit::{committed_reports, findings};

/// `report` with its first killed mutant turned into one of `verdict`, the counts moved with it.
fn with_one_mutant(mut report: Value, verdict: &str) -> Value {
    let killed = report["mutants"]
        .as_array_mut()
        .expect("the mutants")
        .iter_mut()
        .find(|m| m["verdict"] == "killed")
        .expect("a killed mutant");
    killed["verdict"] = json!(verdict);
    let count = report["counts"]["killed"].as_u64().expect("a killed count");
    report["counts"]["killed"] = json!(count - 1);
    report["counts"][verdict] = json!(1);
    report
}

/// An unwitnessed mutant (ESS-MUTATE-004: its suite gained synthesis refusals, or its outcome's
/// scenario was refused by the baseline) was never put to a scenario, so nothing shows the suite
/// would tell it apart. ess exits 3 on it; the audit must refuse it, in every group.
#[test]
fn a_report_with_an_unwitnessed_mutant_fails_the_audit() {
    for (name, report) in committed_reports() {
        assert!(findings(&report).is_empty(), "{name}");
        let report = with_one_mutant(report, "unwitnessed");
        let found = findings(&report);
        assert!(
            !found.is_empty(),
            "{name}: a report whose counts are {} passes the audit, though ess exits 3 on it",
            report["counts"]
        );
    }
}

/// An inconclusive mutant (a scenario it changed was not scored) is neither killed nor shown
/// equivalent. ess exits 3 on it; the audit must refuse it, in every group.
#[test]
fn a_report_with_an_inconclusive_mutant_fails_the_audit() {
    for (name, report) in committed_reports() {
        assert!(findings(&report).is_empty(), "{name}");
        let report = with_one_mutant(report, "inconclusive");
        let found = findings(&report);
        assert!(
            !found.is_empty(),
            "{name}: a report whose counts are {} passes the audit, though ess exits 3 on it",
            report["counts"]
        );
    }
}
