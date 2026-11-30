//! `topospec validate --spec <file> [--digest]`: loads, normalizes and resolves one declaration
//! file and the system files it names (`docs/format.md`), then runs the built-in graph check TS003
//! (`docs/graph.md`). Exit 0 when it is valid, printing its digest with `--digest`; exit 2 with
//! one `<code> <path>: <message>` line per finding on stderr, sorted; exit 1 with one TS003 line
//! per cycle of the build projection on stderr, sorted, and no digest; exit 4 when the output
//! cannot be written (design § 12.2).

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use topospec_core::graph::{LocalPredicates, build_cycles};
use topospec_core::load::load_and_resolve_file;

const USAGE: &str = "usage: topospec validate --spec <file> [--digest]";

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
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--spec" if spec.is_none() => match args.next() {
                Some(path) => spec = Some(path),
                None => return usage("--spec needs a file"),
            },
            "--spec" => return usage("--spec is given twice"),
            "--digest" => digest = true,
            other => return usage(&format!("unknown argument {other:?}")),
        }
    }
    let Some(spec) = spec else {
        return usage("--spec is required");
    };

    let resolved = load_and_resolve_file(Path::new(spec));
    if let Ok(resolved) = &resolved {
        let cycles = build_cycles(resolved, &LocalPredicates);
        if !cycles.is_empty() {
            let text: String = cycles.iter().map(|c| format!("{c}\n")).collect();
            return to_stderr(&text, 1);
        }
    }
    match resolved {
        Ok(resolved) if digest => {
            let mut stdout = io::stdout().lock();
            let written =
                writeln!(stdout, "{}", resolved.topology.digest()).and_then(|()| stdout.flush());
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
        Ok(_) => ExitCode::SUCCESS,
        Err(diagnostics) => {
            let text: String = diagnostics.iter().map(|d| format!("{d}\n")).collect();
            to_stderr(&text, 2)
        }
    }
}
