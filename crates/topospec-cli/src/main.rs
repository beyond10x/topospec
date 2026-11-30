//! `topospec`: a thin command-line entry point over `topospec-core`.
//!
//! Exit codes: 0 success, 1 enforced violation, 2 invalid input or configuration, 3 insufficient
//! evidence, 4 adapter or operational failure.

use std::process::ExitCode;

mod cmd {
    pub mod approval;
    pub mod change;
    pub mod check;
    pub mod discover;
    pub mod discover_cargo;
    pub mod graph;
    pub mod validate;
}

const USAGE: &str = "usage: topospec <validate|graph|change|discover|check|approval> [args]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((name, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match name.as_str() {
        "validate" => cmd::validate::run(rest),
        "graph" => cmd::graph::run(rest),
        "change" => cmd::change::run(rest),
        "discover" => cmd::discover::run(rest),
        "check" => cmd::check::run(rest),
        "approval" => cmd::approval::run(rest),
        other => {
            eprintln!("topospec: unknown subcommand {other:?}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
