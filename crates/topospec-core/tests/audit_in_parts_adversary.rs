//! Adversary cases for story `audit-in-parts` (design § 22 R29 (7) to (11)): the test step's
//! check of the committed group results, `mutation_audit::grouping_findings`, fed the committed
//! results with one group changed in a way that no longer makes the groups together the one run
//! over every class of R29 (7).

use serde_json::{Value, json};

use crate::mutation_audit::{GROUPS, committed_results, grouping_findings};

/// The committed results with `change` applied to the result of the group named `name`.
fn with_group(name: &str, change: impl FnOnce(&mut Value)) -> Vec<(String, Value)> {
    let mut results = committed_results();
    assert!(
        grouping_findings(&results, &GROUPS).is_empty(),
        "the committed grouping holds"
    );
    let (_, result) = results
        .iter_mut()
        .find(|(n, _)| n == name)
        .expect("the group's result");
    change(result);
    results
}

/// R29 (7): the four runs are the one run over every class, so their reports are reports of
/// one specification. A group result from another revision of `spec/` (its report's
/// `spec_digest` differs from the other groups') beside the current ones must fail the
/// grouping; the `sources_digest` of each file is the only thing compared today.
#[test]
fn a_group_report_of_another_specification_fails_the_grouping() {
    let results = with_group(GROUPS[0].name, |r| {
        r["report"]["spec_digest"] = json!("0".repeat(64));
    });
    let found = grouping_findings(&results, &GROUPS);
    assert!(
        !found.is_empty(),
        "a group whose report is of another specification than the other groups' passes"
    );
}

/// R29 (7): the groups make the 94 mutants of the one run, each once. A group whose list holds
/// one mutant twice (its counts unchanged) is not that run and must fail the grouping.
#[test]
fn a_group_listing_one_mutant_twice_fails_the_grouping() {
    let results = with_group(GROUPS[0].name, |r| {
        let mutants = r["report"]["mutants"].as_array_mut().expect("the mutants");
        assert!(mutants.len() >= 2 && mutants[0]["verdict"] == mutants[1]["verdict"]);
        mutants[1] = mutants[0].clone();
    });
    let found = grouping_findings(&results, &GROUPS);
    assert!(
        !found.is_empty(),
        "a group that lists one mutant ID twice passes"
    );
}

/// R29 (8): a group holds its mutants "by its count or its list". A list one mutant shorter
/// than the group's own count of mutants (a mutant dropped from the file) must fail the
/// grouping; only the bound of 30 reads the two today.
#[test]
fn a_group_whose_list_is_shorter_than_its_count_fails_the_grouping() {
    let results = with_group(GROUPS[0].name, |r| {
        r["report"]["mutants"]
            .as_array_mut()
            .expect("the mutants")
            .pop();
    });
    let found = grouping_findings(&results, &GROUPS);
    assert!(
        !found.is_empty(),
        "a group listing fewer mutants than it counts passes"
    );
}

/// R29 (8): each file holds "the command with its `--class` options". A result whose command
/// ran fewer classes than its `classes` field names is a run that never made the mutants of
/// the missing classes; `refusals` reads the same either way (its `grant-drop` and `grant-add`
/// make no mutant), so only the command shows it, and it must fail the grouping.
#[test]
fn a_group_whose_command_runs_fewer_classes_than_it_names_fails_the_grouping() {
    let group = &GROUPS[0];
    let dropped = group.classes[group.classes.len() - 1];
    let results = with_group(group.name, |r| {
        let command = r["command"].as_str().expect("the command").to_string();
        let option = format!(" --class {dropped}");
        assert!(command.contains(&option), "{command}");
        r["command"] = json!(command.replace(&option, ""));
    });
    let found = grouping_findings(&results, &GROUPS);
    assert!(
        !found.is_empty(),
        "a group whose command omits --class {dropped} passes"
    );
}
