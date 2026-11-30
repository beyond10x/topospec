//! `topospec change validate --spec <file> --file <change>`: loads and resolves the topology of
//! `--spec` as `topospec validate` does, reads the change file, applies the change in memory at
//! its base revision and checks the post-state (`docs/change.md`). Exit 2 with one finding line
//! per refusal on stderr, sorted: the spec's or the change file's loader and resolver findings,
//! `TS-STALE-BASE`, or `TS002` for an operation that names what the topology does not hold.
//! Otherwise the post-state's TS003 lines and policy findings are printed on stderr, sorted, and
//! the run exits 1 when there is a cycle or an enforced finding; else it prints
//! `post-state <digest>` and the diff on stdout and exits 0. Exit 4 when the output cannot be
//! written (design § 12.2).

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use topospec_core::change::{self, apply};
use topospec_core::graph::{LocalPredicates, build_cycles};
use topospec_core::load::load_and_resolve_file;
use topospec_core::policy::evaluate;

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

/// One finding per line, sorted.
fn lines<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    let mut lines: Vec<String> = items.into_iter().map(|i| i.to_string()).collect();
    lines.sort();
    lines.iter().map(|line| format!("{line}\n")).collect()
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
        Err(diagnostics) => return to_stderr(&lines(diagnostics), 2),
    };
    let change = match change::load_file(Path::new(file)) {
        Ok(change) => change,
        Err(diagnostics) => return to_stderr(&lines(diagnostics), 2),
    };
    let applied = match apply(&resolved, &change, &LocalPredicates) {
        Ok(applied) => applied,
        Err(refusals) => return to_stderr(&lines(refusals), 2),
    };

    let cycles = build_cycles(&applied.resolved, &LocalPredicates);
    let findings = evaluate(&applied.resolved, &LocalPredicates);
    let failed = !cycles.is_empty() || findings.iter().any(|f| f.enforced(false));
    let text = lines(
        cycles
            .iter()
            .map(ToString::to_string)
            .chain(findings.iter().map(ToString::to_string)),
    );
    if failed {
        return to_stderr(&text, 1);
    }
    if !text.is_empty() {
        let mut stderr = io::stderr().lock();
        if stderr
            .write_all(text.as_bytes())
            .and_then(|()| stderr.flush())
            .is_err()
        {
            return ExitCode::from(4);
        }
    }
    let mut stdout = io::stdout().lock();
    let written = write!(
        stdout,
        "post-state {}\n{}",
        applied.resolved.topology.digest(),
        applied.diff
    )
    .and_then(|()| stdout.flush());
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            to_stderr(
                &format!("topospec change: cannot write the diff: {error}\n"),
                4,
            );
            ExitCode::from(4)
        }
    }
}
