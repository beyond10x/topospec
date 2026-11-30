//! `topospec change validate --spec <file> --file <change>`: loads and resolves the topology of
//! `--spec` as `topospec validate` does, reads the change file, applies the change in memory at
//! its base revision and checks the post-state (`docs/change.md`). Exit 2 with one finding line
//! per refusal on stderr, in the typed order of the core (code, path, message), as `topospec
//! validate` prints its loader findings: the spec's or the change file's loader and resolver
//! findings, `TS-STALE-BASE`, or `TS002` for an operation that names what the topology does not
//! hold. Otherwise the post-state's lines are printed on stderr as `topospec validate` prints them
//! (`policy::check`: TS003 lines, then policy findings in `evaluate` order; then the findings of
//! `lifecycle::check` and the TS015 findings of `approval::exceptions`), then each
//! `TS-LIFECYCLE-TRANSITION` in order of operation, then each TS013 of `approval::change` in order
//! of operation, then each `TS-CONSUMER-REFERENCE`; the run exits 1 when there is a cycle, an
//! enforced finding, a lifecycle finding, an undeclared transition, an operation without its
//! approval (TS013) or a consumer reference, else 0; a TS015 finding is printed and does not fail
//! it, as without `--strict`. Either way it prints `post-state <digest>` and the diff on stdout:
//! the digest identifies the post-state, not its verdict (design § 22 R18 (10)). Exit 4 when the
//! output cannot be written (design § 12.2).

use std::fmt::Display;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use topospec_core::approval;
use topospec_core::change::{self, apply};
use topospec_core::graph::LocalPredicates;
use topospec_core::lifecycle;
use topospec_core::load::load_and_resolve_file;
use topospec_core::policy::check;

const USAGE: &str = "usage: topospec change validate --spec <file> --file <change>";

/// Writes `text` to stderr; a failed write is exit 4, else `code`.
fn to_stderr(text: &str, code: u8) -> ExitCode {
    let mut stderr = io::stderr().lock();
    match stderr
        .write_all(text.as_bytes())
        .and_then(|()| stderr.flush())
    {
        Ok(()) => ExitCode::from(code),
        Err(_) => ExitCode::from(4),
    }
}

fn usage(problem: &str) -> ExitCode {
    to_stderr(&format!("topospec change: {problem}\n{USAGE}\n"), 2)
}

/// One finding per line, in the order given.
fn lines<T: Display>(items: &[T]) -> String {
    items.iter().map(|i| format!("{i}\n")).collect()
}

pub fn run(args: &[String]) -> ExitCode {
    let Some((verb, args)) = args.split_first() else {
        return usage("a verb is required");
    };
    if verb != "validate" {
        return usage(&format!("unknown verb {verb:?}"));
    }
    let mut spec: Option<&str> = None;
    let mut file: Option<&str> = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let slot = match arg.as_str() {
            "--spec" => &mut spec,
            "--file" => &mut file,
            other => return usage(&format!("unknown argument {other:?}")),
        };
        if slot.is_some() {
            return usage(&format!("{arg} is given twice"));
        }
        match args.next() {
            Some(value) => *slot = Some(value.as_str()),
            None => return usage(&format!("{arg} needs a file")),
        }
    }
    let (Some(spec), Some(file)) = (spec, file) else {
        return usage("--spec and --file are required");
    };

    let resolved = match load_and_resolve_file(Path::new(spec)) {
        Ok(resolved) => resolved,
        Err(diagnostics) => return to_stderr(&lines(&diagnostics), 2),
    };
    let change = match change::load_file(Path::new(file)) {
        Ok(change) => change,
        Err(diagnostics) => return to_stderr(&lines(&diagnostics), 2),
    };
    let applied = match apply(&resolved, &change, &LocalPredicates) {
        Ok(applied) => applied,
        Err(refusals) => return to_stderr(&lines(&refusals), 2),
    };

    let checked = check(&applied.resolved, &LocalPredicates);
    let states = lifecycle::check(&applied.resolved);
    let now = super::validate::now();
    let exceptions = approval::exceptions(&applied.resolved, now);
    let approvals = approval::change(&resolved, &change, now);
    let failed = checked.failed(false)
        || !states.is_empty()
        || !applied.transitions.is_empty()
        || !approvals.is_empty()
        || !applied.references.is_empty();
    let text = format!(
        "{}{}{}{}{}{}",
        checked.lines(),
        lines(&states),
        lines(&exceptions),
        lines(&applied.transitions),
        lines(&approvals),
        lines(&applied.references)
    );
    let mut stderr = io::stderr().lock();
    if stderr
        .write_all(text.as_bytes())
        .and_then(|()| stderr.flush())
        .is_err()
    {
        return ExitCode::from(4);
    }
    drop(stderr);
    let mut stdout = io::stdout().lock();
    let written = write!(
        stdout,
        "post-state {}\n{}",
        applied.resolved.topology.digest(),
        applied.diff
    )
    .and_then(|()| stdout.flush());
    match written {
        Ok(()) => ExitCode::from(if failed { 1 } else { 0 }),
        Err(error) => {
            to_stderr(
                &format!("topospec change: cannot write the diff: {error}\n"),
                4,
            );
            ExitCode::from(4)
        }
    }
}
