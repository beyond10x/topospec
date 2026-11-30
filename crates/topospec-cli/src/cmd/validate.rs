//! `topospec validate --spec <file> [--digest] [--strict]`: loads, normalizes and resolves one
//! declaration file and the system and policy files it names (`docs/format.md`), then runs the
//! built-in graph check TS003 (`docs/graph.md`) and the policies of the topology
//! (`docs/policy.md`), and the lifecycle states and assessments of its systems against what the
//! ecosystem declares (`docs/format.md` "Declared lifecycle"). Exit 2 with one `<code> <path>:
//! <message>` line per loader or resolver finding on stderr, in the loader's typed order.
//! Otherwise the lines of `policy::check` are printed on stderr: every TS003 line, then every
//! policy finding in the order `evaluate` returns them (code, policy ID, message;
//! `docs/policy.md`), not sorted again as text; then the findings of `lifecycle::check`
//! (TS-ASSESSMENT-NAME, TS-ASSESSMENT-READING, TS-LIFECYCLE-STATE, by code, path and message);
//! then the TS015 findings of `approval::exceptions` at the time of the run (`docs/policy.md`
//! "Exceptions and approvals", by code, path and message). The run exits 1 when there is a TS003
//! cycle, an enforced policy finding (an `error` finding of a `mode: enforce` policy, or of any
//! policy with `--strict`), a lifecycle finding, or with `--strict` a TS015 finding, and else
//! exits 0, so that a `mode: report` finding is printed and does not fail the run. With
//! `--digest` the digest is printed either way: it identifies the input, not its verdict (design
//! § 22 R18 (10)). Exit 4 when the output cannot be
//! written (design § 12.2).

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use topospec_core::approval;
use topospec_core::graph::LocalPredicates;
use topospec_core::lifecycle;
use topospec_core::load::load_and_resolve_file;
use topospec_core::policy::check;

const USAGE: &str = "usage: topospec validate --spec <file> [--digest] [--strict]";

/// The time of the run, in seconds since 1970-01-01T00:00:00Z: an exception expires against it
/// (TS015). The core reads no clock; the command passes it.
pub(crate) fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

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
    let checked = check(&resolved, &LocalPredicates);
    let lifecycle = lifecycle::check(&resolved);
    let exceptions = approval::exceptions(&resolved, now());
    let code =
        if checked.failed(strict) || !lifecycle.is_empty() || (strict && !exceptions.is_empty()) {
            1
        } else {
            0
        };
    let lines: String = lifecycle
        .iter()
        .chain(&exceptions)
        .map(|f| format!("{f}\n"))
        .collect();
    let mut stderr = io::stderr().lock();
    if stderr
        .write_all(format!("{}{lines}", checked.lines()).as_bytes())
        .and_then(|()| stderr.flush())
        .is_err()
    {
        return ExitCode::from(4);
    }
    drop(stderr);
    if !digest {
        return ExitCode::from(code);
    }
    let mut stdout = io::stdout().lock();
    let written = writeln!(stdout, "{}", resolved.topology.digest()).and_then(|()| stdout.flush());
    match written {
        Ok(()) => ExitCode::from(code),
        Err(error) => {
            to_stderr(
                &format!("topospec validate: cannot write the digest: {error}\n"),
                4,
            );
            ExitCode::from(4)
        }
    }
}
