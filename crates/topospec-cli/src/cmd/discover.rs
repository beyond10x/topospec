//! `topospec discover --adapter github --spec <file> --output <file> [--replay <dir> | --record
//! <dir>] [--api <url>] [--timeout <seconds>]`: observes each repository binding of the spec on
//! GitHub and writes the observations (`docs/observations.md`). `--replay` answers every request
//! from a recording and makes no network request; `--record` writes the responses of a live run
//! as such a recording. `--api` replaces the API's base URL; `--timeout` bounds each live request
//! (default `REQUEST_TIMEOUT`, at most `MAX_TIMEOUT_SECS`). `--adapter cargo` is run by
//! `discover_cargo`.
//!
//! Exit codes (design § 12.2): 0 written; 2 invalid arguments, spec or recording; 4 the adapter
//! failed (a rate limit, no or an unexpected response, a request over its timeout) or the output
//! could not be written. Nothing is written to `--output` unless the run succeeds; the output is
//! written beside it and renamed into place, so a failed write leaves a previous file as it was.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use topospec_adapters::cargo;
use topospec_adapters::clock;
use topospec_adapters::github::{self, ADAPTER, API};
use topospec_adapters::http::{Live, REQUEST_TIMEOUT, Replay};
use topospec_core::lifecycle;
use topospec_core::load::load_and_resolve_file;

const USAGE: &str = "usage: topospec discover --adapter github --spec <file> --output <file> \
                     [--replay <dir> | --record <dir>] [--api <url>] [--timeout <seconds>]";

/// The longest `--timeout` accepted, in seconds.
const MAX_TIMEOUT_SECS: u64 = 300;

/// `--api`'s value as a base URL: `https://`, a host, no user information, query, fragment or
/// whitespace; a final `/` is dropped. A value with a user or password is refused without
/// echoing it, since every adapter message and recording names the URLs built on it.
fn api_base(value: &str) -> Result<&str, String> {
    let after_scheme = value.split_once("://").map_or(value, |(_, rest)| rest);
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return Err(
            "--api names a user or password; give the URL without them (the adapter sends no \
             credential)"
                .to_string(),
        );
    }
    let base = value.strip_suffix('/').unwrap_or(value);
    let host = base.strip_prefix("https://").unwrap_or("");
    if host.is_empty()
        || host.starts_with('/')
        || base.contains(['?', '#'])
        || base.chars().any(char::is_whitespace)
    {
        return Err(format!(
            "--api {value:?} is not an https:// URL without a query"
        ));
    }
    Ok(base)
}

/// `--timeout`'s value: whole seconds, 1 to [`MAX_TIMEOUT_SECS`].
pub(super) fn timeout(value: &str) -> Result<Duration, String> {
    match value.parse::<u64>() {
        Ok(seconds) if (1..=MAX_TIMEOUT_SECS).contains(&seconds) => {
            Ok(Duration::from_secs(seconds))
        }
        _ => Err(format!(
            "--timeout {value:?} is not whole seconds from 1 to {MAX_TIMEOUT_SECS}"
        )),
    }
}

/// Writes `text` to stderr; a failed write is exit 4, else `code`.
pub(super) fn to_stderr(text: &str, code: u8) -> ExitCode {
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
pub(super) fn take<'a>(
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
    if args
        .windows(2)
        .any(|pair| pair[0] == "--adapter" && pair[1] == cargo::ADAPTER)
    {
        return super::discover_cargo::run(args);
    }
    let mut adapter = None;
    let mut spec = None;
    let mut output = None;
    let mut replay = None;
    let mut record = None;
    let mut api = None;
    let mut request_timeout = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let taken = match arg.as_str() {
            "--adapter" => take(&mut adapter, arg, args.next()),
            "--spec" => take(&mut spec, arg, args.next()),
            "--output" => take(&mut output, arg, args.next()),
            "--replay" => take(&mut replay, arg, args.next()),
            "--record" => take(&mut record, arg, args.next()),
            "--api" => take(&mut api, arg, args.next()),
            "--timeout" => take(&mut request_timeout, arg, args.next()),
            other => Err(format!("unknown argument {other:?}")),
        };
        if let Err(problem) = taken {
            return usage(&problem);
        }
    }
    match adapter {
        Some(ADAPTER) => {}
        Some(other) => {
            return usage(&format!(
                "unknown adapter {other:?}; known: {ADAPTER}, {}",
                cargo::ADAPTER
            ));
        }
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
    let api = match api.map(api_base).transpose() {
        Ok(api) => api.unwrap_or(API),
        Err(problem) => return usage(&problem),
    };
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

    let result = match replay {
        Some(dir) => {
            let mut replay = match Replay::open(Path::new(dir)) {
                Ok(replay) => replay,
                Err(error) => return to_stderr(&format!("topospec discover: {error}\n"), 2),
            };
            let observed_at = replay.recorded_at().to_string();
            github::discover_at(api, &topology, &mut replay, &observed_at)
        }
        None => {
            let observed_at = clock::now();
            let live = Live::with_timeout(request_timeout);
            let mut live = match record {
                Some(dir) => live.recording(PathBuf::from(dir), github::trim_for_recording),
                None => live,
            };
            let result = github::discover_at(api, &topology, &mut live, &observed_at);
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
    match write_replacing(Path::new(output), &discovery.observations.to_json()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => to_stderr(
            &format!("topospec discover: cannot write {output}: {error}\n"),
            4,
        ),
    }
}

/// Writes `text` to a temporary file beside `path` and renames it to `path`, so a failed write
/// leaves a previous file at `path` as it was; the temporary file is removed on failure.
pub(super) fn write_replacing(path: &Path, text: &str) -> io::Result<()> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
    let mut temporary = name.to_os_string();
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = path.with_file_name(format!(".{}", temporary.to_string_lossy()));
    let mut file = std::fs::File::create_new(&temporary)?;
    let renamed = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| std::fs::rename(&temporary, path));
    if renamed.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    renamed
}
