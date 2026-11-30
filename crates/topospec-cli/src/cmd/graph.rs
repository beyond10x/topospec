//! `topospec graph --spec <file> --view build --format mermaid` and `topospec graph --spec <file>
//! --format parts-links`: loads, normalizes and resolves a declaration file as `topospec validate`
//! does and prints the projection the view names (`docs/graph.md`), or the `topospec-graph/1`
//! projection of the whole topology (`docs/projection.md`). Exit 0 with the rendering on stdout,
//! also when the projection has a cycle; exit 2 on bad arguments or with the findings of an
//! invalid file on stderr; exit 4 when the output cannot be written (design § 12.2).

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use topospec_core::graph::{Projection, View};
use topospec_core::lifecycle;
use topospec_core::load::load_and_resolve_file;
use topospec_core::project::GraphDocument;

const USAGE: &str = "usage: topospec graph --spec <file> --view build --format mermaid\n       topospec graph --spec <file> --format parts-links";

/// The rendering of a view.
const MERMAID: &str = "mermaid";

/// The `topospec-graph/1` projection of the whole topology; it takes no view.
const PARTS_LINKS: &str = "parts-links";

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
    to_stderr(&format!("topospec graph: {problem}\n{USAGE}\n"), 2)
}

pub fn run(args: &[String]) -> ExitCode {
    let mut spec: Option<&str> = None;
    let mut view: Option<&str> = None;
    let mut format: Option<&str> = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let slot = match arg.as_str() {
            "--spec" => &mut spec,
            "--view" => &mut view,
            "--format" => &mut format,
            other => return usage(&format!("unknown argument {other:?}")),
        };
        if slot.is_some() {
            return usage(&format!("{arg} is given twice"));
        }
        match args.next() {
            Some(value) => *slot = Some(value),
            None => return usage(&format!("{arg} needs a value")),
        }
    }
    let Some(spec) = spec else {
        return usage("--spec is required");
    };
    let view = match (format, view) {
        (None, _) => return usage("--format is required"),
        (Some(PARTS_LINKS), None) => None,
        (Some(PARTS_LINKS), Some(_)) => {
            return usage("--format parts-links projects the whole topology and takes no --view");
        }
        (Some(MERMAID), None) => return usage("--view is required"),
        (Some(MERMAID), Some(view)) => match View::from_wire(view) {
            Some(view) => Some(view),
            None => {
                let known: Vec<&str> = View::ALL.iter().map(|v| v.as_str()).collect();
                return usage(&format!(
                    "unknown view {view:?}; known: {}",
                    known.join(", ")
                ));
            }
        },
        (Some(other), _) => {
            return usage(&format!(
                "unknown format {other:?}; known: {MERMAID}, {PARTS_LINKS}"
            ));
        }
    };

    let resolved = match load_and_resolve_file(Path::new(spec)) {
        Ok(resolved) => resolved,
        Err(diagnostics) => {
            let text: String = diagnostics.iter().map(|d| format!("{d}\n")).collect();
            return to_stderr(&text, 2);
        }
    };
    let findings = lifecycle::check(&resolved);
    if !findings.is_empty() {
        let text: String = findings.iter().map(|f| format!("{f}\n")).collect();
        return to_stderr(&text, 2);
    }
    let rendering = match view {
        Some(view) => Projection::view(&resolved, view).mermaid(),
        None => GraphDocument::project(&resolved).to_yaml(),
    };
    let mut stdout = io::stdout().lock();
    match stdout
        .write_all(rendering.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            to_stderr(
                &format!("topospec graph: cannot write the graph: {error}\n"),
                4,
            );
            ExitCode::from(4)
        }
    }
}
