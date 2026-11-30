//! `topospec check --spec <file> [--projection <file>] [--observations <file>...] [--strict]
//! [--format json|text]`: loads, normalizes and resolves a declaration file as `topospec validate`
//! does, checks it as `topospec validate` does (`policy::check`; with `--strict` also its
//! exceptions at the time of the run, `approval::exceptions`, each TS015 finding a violation) and
//! compares it with the observations (`topospec_core::conform`, `docs/conformance.md`). It prints the answer
//! `topospec-check/1` (JSON) or its text form on stdout and exits by the verdict: 0 PASS, 1 FAIL,
//! 3 UNKNOWN (design § 10.5, § 12.2). `--projection` reads a `topospec-graph/1` projection and checks
//! its source: `--spec`, or else the first that exists of `src/<name>.yaml` beside a projection
//! named `<name>.topospec-graph.yaml`, the `ecosystem.yaml` in the projection's directory and the
//! one above it (design § 22 R26). A projection whose `source.digest` is not its source's digest
//! is refused: as the wrong source when the source is of another ecosystem than the projection's
//! `ecosystem`, else as stale. Each refusal about the source names its file relative to the working
//! directory and whether the lookup found it or `--spec` gave it; the diagnostics of a source the
//! lookup took and that does not load follow a line naming it. Exit 2 on
//! bad arguments or input, with `{"error": "<text>"}` on stdout in the JSON form and a message on
//! stderr in the text form; exit 4 when the output cannot be written.

use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use topospec_adapters::cargo::{self, SystemStatus};
use topospec_core::conform::{self, Coverage, Evidence};
use topospec_core::graph::LocalPredicates;
use topospec_core::lifecycle;
use topospec_core::load::{MAX_INPUT_BYTES, load_and_resolve_file};
use topospec_core::observe::{self, ObservationSet};
use topospec_core::project::GraphDocument;

const USAGE: &str = "usage: topospec check --spec <file> [--projection <file>] [--observations <file>...] [--strict] [--format json|text]\n       topospec check --projection <file> [--observations <file>...] [--strict] [--format json|text]";

/// The output form.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
    Text,
}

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

/// Exit 2 with `message`: `{"error": …}` on stdout in the JSON form, on stderr in the text form.
fn refuse(format: Format, message: &str) -> ExitCode {
    match format {
        Format::Json => {
            let mut text = serde_json::to_string_pretty(&serde_json::json!({ "error": message }))
                .expect("an error serializes");
            text.push('\n');
            write(io::stdout().lock(), &text, 2)
        }
        Format::Text => write(
            io::stderr().lock(),
            &format!("topospec check: {message}\n"),
            2,
        ),
    }
}

/// The arguments of a run.
struct Args {
    spec: Option<String>,
    projection: Option<String>,
    observations: Vec<String>,
    strict: bool,
    format: Format,
}

/// Reads the arguments; the error is the usage message.
fn parse(args: &[String]) -> Result<Args, (Format, String)> {
    let format = match args.iter().position(|a| a == "--format") {
        Some(at) => match args.get(at + 1).map(String::as_str) {
            Some("json") => Format::Json,
            _ => Format::Text,
        },
        None => Format::Text,
    };
    let fail = |problem: String| (format, format!("{problem}\n{USAGE}"));
    let mut parsed = Args {
        spec: None,
        projection: None,
        observations: Vec::new(),
        strict: false,
        format,
    };
    let mut formats = 0;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        i += 1;
        match arg {
            "--spec" | "--projection" => {
                let slot = if arg == "--spec" {
                    &mut parsed.spec
                } else {
                    &mut parsed.projection
                };
                if slot.is_some() {
                    return Err(fail(format!("{arg} is given twice")));
                }
                match args.get(i) {
                    Some(value) if !value.starts_with("--") => *slot = Some(value.clone()),
                    _ => return Err(fail(format!("{arg} needs a file"))),
                }
                i += 1;
            }
            "--observations" => {
                let start = i;
                while i < args.len() && !args[i].starts_with("--") {
                    parsed.observations.push(args[i].clone());
                    i += 1;
                }
                if i == start {
                    return Err(fail("--observations needs a file".to_string()));
                }
            }
            "--strict" if !parsed.strict => parsed.strict = true,
            "--strict" => return Err(fail("--strict is given twice".to_string())),
            "--format" => {
                formats += 1;
                if formats > 1 {
                    return Err(fail("--format is given twice".to_string()));
                }
                match args.get(i).map(String::as_str) {
                    Some("json" | "text") => i += 1,
                    Some(other) => {
                        return Err(fail(format!("unknown format {other:?}; known: json, text")));
                    }
                    None => return Err(fail("--format needs a value".to_string())),
                }
            }
            other => return Err(fail(format!("unknown argument {other:?}"))),
        }
    }
    if parsed.spec.is_none() && parsed.projection.is_none() {
        return Err(fail("--spec or --projection is required".to_string()));
    }
    Ok(parsed)
}

/// Reads a file of at most 16 MiB as text.
fn read(path: &str) -> Result<String, String> {
    let size = std::fs::metadata(path)
        .map_err(|error| format!("{path}: {error}"))?
        .len();
    if size > MAX_INPUT_BYTES as u64 {
        return Err(format!(
            "{path}: over {MAX_INPUT_BYTES} bytes ({size} bytes)"
        ));
    }
    std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
}

/// The evidence of the observation files: `topospec-observations/0.1` sets and
/// `topospec-cargo-evidence/0.1` documents, whose coverage they add. Two observations with one ID
/// are refused.
fn evidence(paths: &[String]) -> Result<Evidence, String> {
    let mut evidence = Evidence::default();
    let mut seen = std::collections::BTreeMap::new();
    for path in paths {
        let text = read(path)?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|error| format!("{path}: $: {error}"))?;
        let schema = value.get("schema").and_then(serde_json::Value::as_str);
        let observations = match schema {
            Some(observe::SCHEMA) => {
                ObservationSet::from_json(&text).map_err(|refusal| format!("{path}: {refusal}"))?
            }
            Some(cargo::SCHEMA) => {
                let read = cargo::Evidence::from_json(&text)
                    .map_err(|error| format!("{path}: {error}"))?;
                for system in &read.coverage.systems {
                    let observed = system.status == SystemStatus::Observed;
                    let gaps = [
                        ("ambiguous", system.ambiguous),
                        ("unexamined", system.unexamined),
                        ("unread", system.unread.len()),
                        ("unresolved", system.unresolved),
                    ]
                    .into_iter()
                    .filter(|&(_, n)| n > 0)
                    .map(|(name, n)| (name.to_string(), n))
                    .collect();
                    evidence.coverage.push(Coverage {
                        system: system.system.clone(),
                        source: system
                            .repository
                            .as_ref()
                            .map(|name| format!("https://github.com/{name}")),
                        revision: system.revision.clone().filter(|_| observed),
                        complete: observed
                            && system.unread.is_empty()
                            && system.unresolved == 0
                            && system.ambiguous == 0
                            && system.unexamined == 0,
                        gaps,
                    });
                }
                read.observations
            }
            _ => {
                return Err(format!(
                    "{path}: $.schema: not {} or {}",
                    observe::SCHEMA,
                    cargo::SCHEMA
                ));
            }
        };
        for o in observations.observations() {
            if let Some(first) = seen.insert(o.id.clone(), path.clone()) {
                return Err(format!(
                    "{path}: the observation {} is also in {first}",
                    o.id
                ));
            }
            evidence.observations.push(o.clone());
        }
    }
    Ok(evidence)
}

/// The suffix of a projection's file name that names its source under `src/`.
const PROJECTION_SUFFIX: &str = ".topospec-graph.yaml";

/// The candidate sources of the projection at `projection`, in order: for
/// `<dir>/<name>.topospec-graph.yaml` first `<dir>/src/<name>.yaml`, then for every projection
/// `<dir>/ecosystem.yaml` and `<dir>/../ecosystem.yaml` (design § 22 R26).
fn candidates(projection: &str) -> Vec<PathBuf> {
    let path = Path::new(projection);
    let dir = match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    let mut found = Vec::new();
    if let Some(name) = path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(PROJECTION_SUFFIX))
        .filter(|name| !name.is_empty())
    {
        found.push(dir.join("src").join(format!("{name}.yaml")));
    }
    found.push(dir.join("ecosystem.yaml"));
    found.push(dir.join("../ecosystem.yaml"));
    found
}

/// How the source of a run was taken; a refusal about the source says which.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Taken {
    /// Found by the lookup of [`source_of`].
    Lookup,
    /// Named by `--spec`.
    Spec,
}

impl Taken {
    fn phrase(self) -> &'static str {
        match self {
            Taken::Lookup => "found by the lookup",
            Taken::Spec => "given by --spec",
        }
    }
}

/// `path` as a refusal names it: relative to the working directory, `..` for each directory above
/// it, without `.` components. A `..` in `path` stays as written, since a symbolic link may stand
/// before it. Without a working directory, `path` as given.
fn shown(path: &Path) -> String {
    let Ok(cwd) = std::env::current_dir() else {
        return path.display().to_string();
    };
    let absolute = cwd.join(path);
    let parts: Vec<Component> = absolute
        .components()
        .filter(|part| *part != Component::CurDir)
        .collect();
    let base: Vec<Component> = cwd.components().collect();
    let common = parts
        .iter()
        .zip(&base)
        .take_while(|(part, base)| part == base)
        .count();
    let mut relative = PathBuf::new();
    for _ in common..base.len() {
        relative.push("..");
    }
    for part in &parts[common..] {
        relative.push(part.as_os_str());
    }
    if relative.as_os_str().is_empty() {
        ".".to_string()
    } else {
        relative.display().to_string()
    }
}

/// The source of the projection at `projection`: the first of its candidates that exists, or the
/// refusal naming them all.
fn source_of(projection: &str) -> Result<PathBuf, String> {
    let candidates = candidates(projection);
    if let Some(found) = candidates.iter().find(|path| path.is_file()) {
        return Ok(found.clone());
    }
    let names: Vec<String> = candidates.iter().map(|path| shown(path)).collect();
    let listed = match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    };
    Err(format!(
        "the projection has no source: none of {listed} exists, and no --spec"
    ))
}

/// The ecosystem a projection is of, its `ecosystem` member; `None` when it has none.
fn projected_ecosystem(text: &str) -> Option<String> {
    let value: serde_yaml_ng::Value = serde_yaml_ng::from_str(text).ok()?;
    value.get("ecosystem")?.as_str().map(ToString::to_string)
}

pub fn run(args: &[String]) -> ExitCode {
    let args = match parse(args) {
        Ok(args) => args,
        Err((format, message)) => return refuse(format, &message),
    };
    let format = args.format;
    let (spec, taken) = match (&args.spec, &args.projection) {
        (Some(spec), _) => (PathBuf::from(spec), Taken::Spec),
        (None, Some(projection)) => match source_of(projection) {
            Ok(path) => (path, Taken::Lookup),
            Err(message) => return refuse(format, &message),
        },
        (None, None) => unreachable!("parse requires one"),
    };
    let resolved = match load_and_resolve_file(&spec) {
        Ok(resolved) => resolved,
        Err(diagnostics) => {
            let mut text = Vec::new();
            if taken == Taken::Lookup {
                text.push(format!(
                    "the lookup took {} as the projection's source, and it does not load or resolve:",
                    shown(&spec)
                ));
            }
            text.extend(diagnostics.iter().map(ToString::to_string));
            return refuse(format, &text.join("\n"));
        }
    };
    let findings = lifecycle::check(&resolved);
    if !findings.is_empty() {
        let mut text = Vec::new();
        if taken == Taken::Lookup {
            text.push(format!(
                "the lookup took {} as the projection's source, and its systems are not in its lifecycle:",
                shown(&spec)
            ));
        }
        text.extend(findings.iter().map(ToString::to_string));
        return refuse(format, &text.join("\n"));
    }
    let file = format!("{}, {}", shown(&spec), taken.phrase());
    if let Some(projection) = &args.projection {
        let text = match read(projection) {
            Ok(text) => text,
            Err(message) => return refuse(format, &message),
        };
        let digest = match conform::projection_digest(&text) {
            Ok(digest) => digest,
            Err(message) => return refuse(format, &message),
        };
        let current = resolved.topology.digest();
        if digest != current {
            let source = GraphDocument::project(&resolved).ecosystem;
            if let Some(projected) = projected_ecosystem(&text).filter(|p| *p != source) {
                return refuse(
                    format,
                    &format!(
                        "the wrong source: the projection is of the ecosystem {projected:?}, and {file}, is of the ecosystem {source:?}"
                    ),
                );
            }
            return refuse(
                format,
                &format!(
                    "the projection is stale: its source.digest {digest} is not the digest of its source, {current}; its source is {file}"
                ),
            );
        }
    }
    let evidence = if args.observations.is_empty() {
        None
    } else {
        match evidence(&args.observations) {
            Ok(evidence) => Some(evidence),
            Err(message) => return refuse(format, &message),
        }
    };
    let report = conform::check(
        &resolved,
        evidence.as_ref(),
        args.strict,
        &LocalPredicates,
        super::validate::now(),
    );
    let text = match format {
        Format::Json => report.to_json(),
        Format::Text => report.to_text(),
    };
    write(io::stdout().lock(), &text, report.exit_code())
}
