//! The one integration-test binary of `topospec-cli`: one module per core module, and the
//! subcommands the `topospec` command registers.

mod change;
mod conform;
mod graph;
mod load;
mod model;
mod observe;
mod policy;
mod resolve;
mod subcommands;
