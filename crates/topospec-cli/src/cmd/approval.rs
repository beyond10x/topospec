//! `topospec approval digest --spec <file>` and `topospec approval digest --change <file>`: print
//! the revision an approval of each subject must name (`docs/policy.md` "Exceptions and
//! approvals", design § 22 R31). With `--spec` the declaration file loads and resolves as
//! `topospec validate` reads it, and one line `exception <id> <digest>` is printed per exception,
//! in order of ID (`approval::exception_digest`). With `--change` the change file loads, and one
//! line `change <id> <digest>` is printed (`approval::change_digest`), the revision of an approval
//! of its transitions and of its other operations alike. Exit 2 with a usage line on bad
//! arguments, or with the loader's lines on stderr for a file that does not load; exit 4 when the
//! output cannot be written.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use topospec_core::approval::{change_digest, exception_digest};
use topospec_core::change;
use topospec_core::load::load_and_resolve_file;

const USAGE: &str = "usage: topospec approval digest --spec <file>\n       topospec approval digest --change <file>";

/// Writes `text` to `stream`; a failed write is exit 4, else `code`.
fn write(mut stream: impl Write, text: &str, code: u8) -> ExitCode {
    match stream
        .write_all(text.as_bytes())
        .and_then(|()| stream.flush())
    {
        Ok(()) => ExitCode::from(code),
        Err(_) => ExitCode::from(4),
    }
}

fn usage(problem: &str) -> ExitCode {
    write(
        io::stderr().lock(),
        &format!("topospec approval: {problem}\n{USAGE}\n"),
        2,
    )
}

pub fn run(args: &[String]) -> ExitCode {
    let Some((verb, args)) = args.split_first() else {
        return usage("a verb is required");
    };
    if verb != "digest" {
        return usage(&format!("unknown verb {verb:?}"));
    }
    let (flag, file) = match args {
        [flag, file] if (flag == "--spec" || flag == "--change") && !file.starts_with("--") => {
            (flag.as_str(), file.as_str())
        }
        [flag] if flag == "--spec" || flag == "--change" => {
            return usage(&format!("{flag} needs a file"));
        }
        _ => return usage("exactly one of --spec <file> and --change <file> is required"),
    };
    let lines = if flag == "--spec" {
        match load_and_resolve_file(Path::new(file)) {
            Ok(resolved) => resolved
                .topology
                .exceptions
                .iter()
                .map(|e| format!("exception {} {}\n", e.id, exception_digest(e)))
                .collect::<String>(),
            Err(diagnostics) => {
                let text: String = diagnostics.iter().map(|d| format!("{d}\n")).collect();
                return write(io::stderr().lock(), &text, 2);
            }
        }
    } else {
        match change::load_file(Path::new(file)) {
            Ok(change) => format!("change {} {}\n", change.id, change_digest(&change)),
            Err(diagnostics) => {
                let text: String = diagnostics.iter().map(|d| format!("{d}\n")).collect();
                return write(io::stderr().lock(), &text, 2);
            }
        }
    };
    write(io::stdout().lock(), &lines, 0)
}
