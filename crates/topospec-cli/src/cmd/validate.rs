//! `topospec validate --spec <file> [--digest]`: loads, normalizes and resolves one declaration
//! file (`docs/format.md`). Exit 0 when it is valid, printing its digest with `--digest`; exit 2
//! with one `<code> <path>: <message>` line per finding on stderr, sorted; exit 4 when the
//! output cannot be written (design § 12.2).

use std::fs::File;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use topospec_core::load::{MAX_INPUT_BYTES, load_bytes};
use topospec_core::resolve::resolve;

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

/// The file's bytes, at most one byte past the limit, so an oversized file is never read whole.
fn read_bounded(path: &str) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_INPUT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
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

    let bytes = match read_bounded(spec) {
        Ok(bytes) => bytes,
        Err(error) => {
            return to_stderr(
                &format!("topospec validate: cannot read {spec}: {error}\n"),
                2,
            );
        }
    };
    match load_bytes(&bytes).and_then(|topology| resolve(&topology)) {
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
