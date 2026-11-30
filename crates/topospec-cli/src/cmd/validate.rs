//! `topospec validate --spec <file> [--digest]`: loads, normalizes and resolves one declaration
//! file (`docs/format.md`). Exit 0 when it is valid, printing its digest with `--digest`; exit 2
//! with one `<code> <path>: <message>` line per finding on stderr, sorted.

use std::process::ExitCode;

use topospec_core::load::load_str;
use topospec_core::resolve::resolve;

const USAGE: &str = "usage: topospec validate --spec <file> [--digest]";

fn usage(problem: &str) -> ExitCode {
    eprintln!("topospec validate: {problem}\n{USAGE}");
    ExitCode::from(2)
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

    let text = match std::fs::read_to_string(spec) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("topospec validate: cannot read {spec}: {error}");
            return ExitCode::from(2);
        }
    };
    match load_str(&text).and_then(|topology| resolve(&topology)) {
        Ok(resolved) => {
            if digest {
                println!("{}", resolved.topology.digest());
            }
            ExitCode::SUCCESS
        }
        Err(diagnostics) => {
            for diagnostic in diagnostics {
                eprintln!("{diagnostic}");
            }
            ExitCode::from(2)
        }
    }
}
