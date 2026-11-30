//! `topospec graph --spec <file> --view build --format mermaid`: loads, normalizes and resolves a
//! declaration file as `topospec validate` does and prints the projection the view names
//! (`docs/graph.md`). Exit 0 with the rendering on stdout, also when the projection has a cycle;
//! exit 2 on bad arguments or with the findings of an invalid file on stderr; exit 4 when the
//! output cannot be written (design § 12.2).

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use topospec_core::graph::{Projection, View};
use topospec_core::load::load_and_resolve_file;

const USAGE: &str = "usage: topospec graph --spec <file> --view build --format mermaid";

/// The one rendering so far.
const MERMAID: &str = "mermaid";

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
    let Some(view) = view else {
        return usage("--view is required");
    };
    let Some(view) = View::from_wire(view) else {
        let known: Vec<&str> = View::ALL.iter().map(|v| v.as_str()).collect();
        return usage(&format!(
            "unknown view {view:?}; known: {}",
            known.join(", ")
        ));
    };
    match format {
        None => return usage("--format is required"),
        Some(MERMAID) => {}
        Some(other) => return usage(&format!("unknown format {other:?}; known: {MERMAID}")),
    }

    let resolved = match load_and_resolve_file(Path::new(spec)) {
        Ok(resolved) => resolved,
        Err(diagnostics) => {
            let text: String = diagnostics.iter().map(|d| format!("{d}\n")).collect();
            return to_stderr(&text, 2);
        }
    };
    let rendering = Projection::view(&resolved, view).mermaid();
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
