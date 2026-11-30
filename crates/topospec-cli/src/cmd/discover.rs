//! `topospec discover --adapter github --spec <file> --output <file> [--replay <dir> | --record
//! <dir>]`: observes each repository binding of the spec on GitHub and writes the observations
//! (`docs/observations.md`). `--replay` answers every request from a recording and makes no
//! network request; `--record` writes the responses of a live run as such a recording.
//!
//! Exit codes (design § 12.2): 0 written; 2 invalid arguments, spec or recording; 4 the adapter
//! failed (a rate limit, no or an unexpected response) or the output could not be written. Nothing
//! is written to `--output` unless the run succeeds.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use topospec_adapters::clock;
use topospec_adapters::github::{self, ADAPTER};
use topospec_adapters::http::{Live, Replay};
use topospec_core::load::load_and_resolve_file;

const USAGE: &str = "usage: topospec discover --adapter github --spec <file> --output <file> \
                     [--replay <dir> | --record <dir>]";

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
    to_stderr(&format!("topospec discover: {problem}\n{USAGE}\n"), 2)
}

/// The value after `flag`, once.
fn take<'a>(
    slot: &mut Option<&'a str>,
    flag: &str,
    value: Option<&'a String>,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("{flag} is given twice"));
    }
    match value {
        Some(value) => {
            *slot = Some(value);
            Ok(())
        }
        None => Err(format!("{flag} needs a value")),
    }
}

pub fn run(args: &[String]) -> ExitCode {
    let mut adapter = None;
    let mut spec = None;
    let mut output = None;
    let mut replay = None;
    let mut record = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let taken = match arg.as_str() {
            "--adapter" => take(&mut adapter, arg, args.next()),
            "--spec" => take(&mut spec, arg, args.next()),
            "--output" => take(&mut output, arg, args.next()),
            "--replay" => take(&mut replay, arg, args.next()),
            "--record" => take(&mut record, arg, args.next()),
            other => Err(format!("unknown argument {other:?}")),
        };
        if let Err(problem) = taken {
            return usage(&problem);
        }
    }
    match adapter {
        Some(ADAPTER) => {}
        Some(other) => return usage(&format!("unknown adapter {other:?}; known: {ADAPTER}")),
        None => return usage("--adapter is required"),
    }
    let Some(spec) = spec else {
        return usage("--spec is required");
    };
    let Some(output) = output else {
        return usage("--output is required");
    };
    if replay.is_some() && record.is_some() {
        return usage("--replay and --record exclude each other");
    }

    let topology = match load_and_resolve_file(Path::new(spec)) {
        Ok(resolved) => resolved.topology,
        Err(diagnostics) => {
            let text: String = diagnostics.iter().map(|d| format!("{d}\n")).collect();
            return to_stderr(&text, 2);
        }
    };

    let result = match replay {
        Some(dir) => {
            let mut replay = match Replay::open(Path::new(dir)) {
                Ok(replay) => replay,
                Err(error) => return to_stderr(&format!("topospec discover: {error}\n"), 2),
            };
            let observed_at = replay.recorded_at().to_string();
            github::discover(&topology, &mut replay, &observed_at)
        }
        None => {
            let observed_at = clock::now();
            let mut live = match record {
                Some(dir) => Live::recording(PathBuf::from(dir)),
                None => Live::new(),
            };
            let result = github::discover(&topology, &mut live, &observed_at);
            if let Err(error) = live.write_recording(&observed_at) {
                return to_stderr(&format!("topospec discover: {error}\n"), 4);
            }
            result
        }
    };

    let discovery = match result {
        Ok(discovery) => discovery,
        Err(error) => return to_stderr(&format!("topospec discover: {error}\n"), 4),
    };
    let notes: String = discovery
        .skipped
        .iter()
        .map(|skipped| format!("topospec discover: {ADAPTER}: skipped {skipped}\n"))
        .collect();
    let mut stderr = io::stderr().lock();
    if stderr
        .write_all(notes.as_bytes())
        .and_then(|()| stderr.flush())
        .is_err()
    {
        return ExitCode::from(4);
    }
    drop(stderr);
    match std::fs::write(output, discovery.observations.to_json()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => to_stderr(
            &format!("topospec discover: cannot write {output}: {error}\n"),
            4,
        ),
    }
}
