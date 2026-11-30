//! Adversarial cases for story `benchmark-cpu-time` (design § 16, § 22 R28 (5), (8)): the work
//! bound counts the allocations of the validate run "as the command runs it", so every call of
//! `topospec validate` on the resolved topology must be in the measured run.

/// The callee of each call in `source` that takes `&resolved` as its first argument, as written
/// (`check`, `lifecycle::check`), in the order of the source.
fn calls_on_resolved(source: &str) -> Vec<String> {
    let mut callees = Vec::new();
    let mut from = 0;
    while let Some(at) = source[from..].find("(&resolved") {
        let end = from + at;
        let start = source[..end]
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
            .map_or(0, |i| i + 1);
        if start < end {
            callees.push(source[start..end].to_string());
        }
        from = end + "(&resolved".len();
    }
    callees
}

/// Whether `body` calls `callee` on `&resolved`, with no longer path in front of it.
fn calls(body: &str, callee: &str) -> bool {
    let call = format!("{callee}(&resolved");
    body.match_indices(&call).any(|(at, _)| {
        !body[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':')
    })
}

/// Design § 22 R28 (5) and (8): the benchmark measures the whole of `topospec validate --strict
/// --digest` as the command runs it, "from the start of load and resolve to the digest written".
/// Every check `crates/topospec-cli/src/cmd/validate.rs` runs on the resolved topology is a call
/// of `validate_as_the_command_does` too, so its allocations are counted and bounded. The command
/// also runs `lifecycle::check` and `approval::exceptions` (stories `declared-lifecycle` and
/// `approval-records`); the benchmark runs neither, and its own source check only looks for the
/// five calls it already makes.
#[test]
fn the_work_bound_counts_every_check_the_validate_command_runs() {
    let validate = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../topospec-cli/src/cmd/validate.rs"),
    )
    .expect("validate.rs");
    let command = calls_on_resolved(&validate);
    assert!(
        command.iter().any(|c| c == "check"),
        "validate.rs runs the policies: {command:?}"
    );

    let this = include_str!("load_speed.rs");
    let body = &this[this
        .find("fn validate_as_the_command_does")
        .expect("the benchmark's run")..];
    let body = &body[..body.find("\n}\n").expect("its end")];
    let missing: Vec<&String> = command.iter().filter(|c| !calls(body, c)).collect();
    assert!(
        missing.is_empty(),
        "topospec validate runs {command:?} on the resolved topology; the measured run of the \
         work bound does not run {missing:?}, so their allocations are not counted"
    );
}

#[test]
fn calls_on_resolved_reads_each_callee_with_its_path() {
    let source =
        "let a = check(&resolved, &x);\nlet b = lifecycle::check(&resolved);\nf(&resolved_other)";
    assert_eq!(
        calls_on_resolved(source),
        ["check", "lifecycle::check", "f"]
    );
    assert!(calls(source, "check"));
    assert!(calls(source, "lifecycle::check"));
    assert!(!calls("lifecycle::check(&resolved)", "check"));
    assert!(!calls(source, "approval::exceptions"));
}
