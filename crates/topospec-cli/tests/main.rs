//! The one integration-test binary of `topospec-cli`: one module per core module, the CI path
//! list (`prose_paths`), the negative fixtures (`negative`) and the
//! subcommands the `topospec` command registers.

mod approval;
mod approval_adversary;
mod change;
mod change_adversary;
mod conform;
mod conform_adversary;
mod discover_cargo;
mod getting_started;
mod graph;
mod graph_adversary;
mod layout;
mod lifecycle;
mod lifecycle_adversary;
mod load;
mod load_adversary;
mod model;
mod negative;
mod negative_adversary;
mod observe;
mod observe_adversary;
mod policy;
mod policy_adversary;
mod project;
mod projection_source;
mod prose_paths;
mod prose_paths_adversary;
mod resolve;
mod subcommands;
mod system_files_adversary;
