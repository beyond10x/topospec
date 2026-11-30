//! `topospec discover --adapter cargo --spec <file> --observations <file> --output <file>
//! [--replay <dir> | --record <dir>] [--timeout <seconds>]`: reads the Cargo manifests of each
//! repository the GitHub observations `--observations` pinned, and each package binding of the
//! spec, and writes the Cargo evidence (`docs/cargo-evidence.md`). `--replay` answers every
//! request from a recording and makes no network request; `--record` writes the responses of a
//! live run as such a recording. `--timeout` bounds each live request.
//!
//! Exit codes (design § 12.2): 0 written; 2 invalid arguments, spec, observations or recording;
//! 4 the adapter failed or the output could not be written. Nothing is written to `--output`
//! unless the run succeeds.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use topospec_adapters::cargo::{self, ADAPTER};
use topospec_adapters::clock;
use topospec_adapters::http::{Live, REQUEST_TIMEOUT, Replay};
use topospec_core::lifecycle;
use topospec_core::load::{MAX_INPUT_BYTES, load_and_resolve_file};
use topospec_core::observe::ObservationSet;

use super::discover::{take, timeout, to_stderr, write_replacing};

const USAGE: &str = "usage: topospec discover --adapter cargo --spec <file> --observations <file> \
                     --output <file> [--replay <dir> | --record <dir>] [--timeout <seconds>]";

fn usage(problem: &str) -> ExitCode {
    to_stderr(&format!("topospec discover: {problem}\n{USAGE}\n"), 2)
}

/// The GitHub observations at `path`; a refusal is the message to print.
fn observations(path: &str) -> Result<ObservationSet, String> {
    let size = std::fs::metadata(path)
        .map_err(|error| format!("cannot read {path}: {error}"))?
        .len();
    if size > MAX_INPUT_BYTES as u64 {
        return Err(format!("{path}: over {MAX_INPUT_BYTES} bytes"));
    }
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    ObservationSet::from_json(&text).map_err(|refusal| format!("{path}: {refusal}"))
}

pub fn run(args: &[String]) -> ExitCode {
    let mut adapter = None;
    let mut spec = None;
    let mut github = None;
    let mut output = None;
    let mut replay = None;
    let mut record = None;
    let mut request_timeout = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let taken = match arg.as_str() {
            "--adapter" => take(&mut adapter, arg, args.next()),
            "--spec" => take(&mut spec, arg, args.next()),
            "--observations" => take(&mut github, arg, args.next()),
            "--output" => take(&mut output, arg, args.next()),
            "--replay" => take(&mut replay, arg, args.next()),
            "--record" => take(&mut record, arg, args.next()),
            "--timeout" => take(&mut request_timeout, arg, args.next()),
            other => Err(format!("unknown argument {other:?}")),
        };
        if let Err(problem) = taken {
            return usage(&problem);
        }
    }
    if adapter != Some(ADAPTER) {
        return usage(&format!("--adapter is not {ADAPTER}"));
    }
    let Some(spec) = spec else {
        return usage("--spec is required");
    };
    let Some(github) = github else {
        return usage(
            "--observations is required: the GitHub observations that pin each repository's commit",
        );
    };
    let Some(output) = output else {
        return usage("--output is required");
    };
    if replay.is_some() && record.is_some() {
        return usage("--replay and --record exclude each other");
    }
    let request_timeout = match request_timeout.map(timeout).transpose() {
        Ok(request_timeout) => request_timeout.unwrap_or(REQUEST_TIMEOUT),
        Err(problem) => return usage(&problem),
    };

    let topology = match load_and_resolve_file(Path::new(spec)) {
        Ok(resolved) => {
            let findings = lifecycle::check(&resolved);
            if !findings.is_empty() {
                let text: String = findings.iter().map(|f| format!("{f}\n")).collect();
                return to_stderr(&text, 2);
            }
            resolved.topology
        }
        Err(diagnostics) => {
            let text: String = diagnostics.iter().map(|d| format!("{d}\n")).collect();
            return to_stderr(&text, 2);
        }
    };
    let repositories = match observations(github) {
        Ok(repositories) => repositories,
        Err(problem) => return to_stderr(&format!("topospec discover: {problem}\n"), 2),
    };

    let result = match replay {
        Some(dir) => {
            let mut replay = match Replay::open(Path::new(dir)) {
                Ok(replay) => replay,
                Err(error) => return to_stderr(&format!("topospec discover: {error}\n"), 2),
            };
            let observed_at = replay.recorded_at().to_string();
            cargo::discover(&topology, &repositories, &mut replay, &observed_at)
        }
        None => {
            let observed_at = clock::now();
            let live = Live::with_timeout(request_timeout);
            let mut live = match record {
                Some(dir) => live.recording(PathBuf::from(dir), cargo::trim_for_recording),
                None => live,
            };
            let result = cargo::discover(&topology, &repositories, &mut live, &observed_at);
            if let Err(error) = live.write_recording(&observed_at) {
                return to_stderr(&format!("topospec discover: {error}\n"), 4);
            }
            result
        }
    };

    let evidence = match result {
        Ok(evidence) => evidence,
        Err(error) => return to_stderr(&format!("topospec discover: {error}\n"), 4),
    };
    match write_replacing(Path::new(output), &evidence.to_json()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => to_stderr(
            &format!("topospec discover: cannot write {output}: {error}\n"),
            4,
        ),
    }
}
