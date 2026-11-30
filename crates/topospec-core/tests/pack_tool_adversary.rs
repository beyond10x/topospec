//! Adversarial cases of story `pack-tool` (design § 22 R24): what `docs/metaspec-pack.md` tells a
//! reader about the `tool` section, held to what MetaSpec 0.2.0 does with it. The gate does not
//! run MetaSpec; each case states the rule of MetaSpec 0.2.0 it holds the page to
//! (`crates/metaspec-core/src/tool.rs`, `adapter.rs` and `pack.rs`, tag 0.2.0).

use std::path::Path;

fn page() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/metaspec-pack.md");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()))
}

/// MetaSpec 0.2.0's `pack check` looks for the tool `run` names: a path inside the pack that is no
/// file is `state: not_found` with the warning `tool_not_started`. `run` is
/// `target/debug/topospec`, which no checkout holds until the CLI is built, so the steps that
/// write `docs/pack-check.json` (`state: found`, `warnings: []`, R24 (3)) build it first, before
/// the line that writes the record; otherwise the record they write from a clean checkout is not
/// the committed one.
#[test]
fn the_steps_that_record_pack_check_build_the_tool_before_they_record_it() {
    let page = page();
    let lines: Vec<&str> = page.lines().collect();
    let record = lines
        .iter()
        .position(|l| l.contains("> docs/pack-check.json"))
        .expect("docs/metaspec-pack.md shows the command that writes docs/pack-check.json");
    let build = lines
        .iter()
        .position(|l| l.contains("cargo build -p topospec-cli"));
    assert!(
        build.is_some_and(|b| b < record),
        "docs/metaspec-pack.md writes docs/pack-check.json at line {} without building \
         target/debug/topospec first (first build step: {:?}); from a clean checkout that \
         records the tool not_found and a warning tool_not_started",
        record + 1,
        build.map(|b| b + 1)
    );
}

/// MetaSpec 0.2.0's check adapter reads the text at `error` first: a text there refuses the run
/// whatever the exit code (`adapter.rs`, `First::Error`), and `render` prints `check refused` with
/// that text. An exit-2 answer of `topospec check` is `{"error": …}`, so the page's row for `exit`
/// says the run is refused, not that it failed (`check failed` is MetaSpec's state for a run
/// without an answer, such as a tool that cannot be started).
#[test]
fn the_page_says_an_exit_2_answer_is_refused_as_metaspec_reports_it() {
    let page = page();
    let row = page
        .lines()
        .find(|l| l.starts_with("| `exit` |"))
        .expect("docs/metaspec-pack.md has a row for `exit` in the table of `verbs.check`");
    assert!(
        row.contains("refused") && !row.contains("as failed"),
        "the row `{row}` describes exit 2 as a failed run; MetaSpec 0.2.0 reports `check refused` \
         with the text at `error`"
    );
}
