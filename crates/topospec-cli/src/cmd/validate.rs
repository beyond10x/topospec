//! `topospec validate --spec <file> [--digest] [--strict]`: loads, normalizes and resolves one
//! declaration file and the system and policy files it names (`docs/format.md`), then runs the
//! built-in graph check TS003 (`docs/graph.md`) and the policies of the topology
//! (`docs/policy.md`). Exit 2 with one `<code> <path>: <message>` line per loader or resolver
//! finding on stderr, sorted. Otherwise every TS003 line is printed on stderr, then every policy
//! finding in the order `evaluate` returns them (code, policy ID, message; `docs/policy.md`), not
//! sorted again as text: the run exits 1, with no digest, when there is a TS003 cycle or an enforced
//! policy finding (an `error` finding of a `mode: enforce` policy, or of any policy with
//! `--strict`), and else exits 0, printing the digest with `--digest`, so that a `mode: report`
//! finding is printed and does not fail the run. Exit 4 when the output cannot be written (design
//! § 12.2).

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use topospec_core::graph::{LocalPredicates, build_cycles};
use topospec_core::load::load_and_resolve_file;
use topospec_core::policy::evaluate;

const USAGE: &str = "usage: topospec validate --spec <file> [--digest] [--strict]";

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
    to_stderr(&format!("topospec validate: {problem}\n{USAGE}\n"), 2)
}

pub fn run(args: &[String]) -> ExitCode {
    let mut spec: Option<&str> = None;
    let mut digest = false;
    let mut strict = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--spec" if spec.is_none() => match args.next() {
                Some(path) => spec = Some(path),
                None => return usage("--spec needs a file"),
            },
            "--spec" => return usage("--spec is given twice"),
            "--digest" => digest = true,
            "--strict" if !strict => strict = true,
            "--strict" => return usage("--strict is given twice"),
            other => return usage(&format!("unknown argument {other:?}")),
        }
    }
    let Some(spec) = spec else {
        return usage("--spec is required");
    };

    let resolved = match load_and_resolve_file(Path::new(spec)) {
        Ok(resolved) => resolved,
        Err(diagnostics) => {
            let text: String = diagnostics.iter().map(|d| format!("{d}\n")).collect();
            return to_stderr(&text, 2);
        }
    };
    let cycles = build_cycles(&resolved, &LocalPredicates);
    let findings = evaluate(&resolved, &LocalPredicates);
    let failed = !cycles.is_empty() || findings.iter().any(|f| f.enforced(strict));
    let text: String = cycles
        .iter()
        .map(ToString::to_string)
        .chain(findings.iter().map(ToString::to_string))
        .map(|line| format!("{line}\n"))
        .collect();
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
    if !digest {
        return ExitCode::SUCCESS;
    }
    let mut stdout = io::stdout().lock();
    let written = writeln!(stdout, "{}", resolved.topology.digest()).and_then(|()| stdout.flush());
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            to_stderr(
                &format!("topospec validate: cannot write the digest: {error}\n"),
                4,
            );
            ExitCode::from(4)
        }
    }
}
