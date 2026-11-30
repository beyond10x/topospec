//! Adversarial cases of story `invalid-edge-in-ci`: the guard of design § 22 R25 (3), "a step's
//! tasks are expanded through `Taskfile.yml`, and every step whose expansion names [a build word]
//! carries the prose-only skip". The guard is `step_tasks` (the tasks a step runs) and `task_text`
//! (what a task runs) of `negative`; a step it reads no build from is never asked for the skip.

use serde_yaml_ng::Value as Yaml;

use crate::negative::{step_tasks, task_text};
use crate::prose_paths::build_words;

/// `task --silent topology:validate` runs the task `topology:validate`. `step_tasks` stops at the
/// first word that starts with `-`, so it reads no task from that line, and a step written so,
/// without the skip, passes `every_step_that_builds_through_a_task_is_skipped_on_prose_only`.
#[test]
fn step_tasks_reads_the_task_name_after_a_flag() {
    assert_eq!(
        step_tasks("      - name: x\n        run: task --silent topology:validate\n"),
        ["topology:validate"]
    );
}

/// Task runs the `deps` of a task before its `cmds`, so a task whose dependency runs cargo builds.
/// `task_text` expands only `cmds`, so a step that runs such a task, without the skip, passes the
/// guard.
#[test]
fn task_text_expands_the_deps_of_a_task() {
    let taskfile: Yaml = serde_yaml_ng::from_str(
        "version: '3'\ntasks:\n  step:\n    deps: [build]\n    cmds:\n      - echo done\n  build:\n    cmds:\n      - cargo build --locked\n",
    )
    .expect("YAML");
    assert_eq!(build_words(&task_text(&taskfile, "step", 0)), ["cargo"]);
}
