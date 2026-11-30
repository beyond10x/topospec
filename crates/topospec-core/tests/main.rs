//! The one integration-test binary of `topospec-core`: one module per core module, and the
//! check that the core reaches no network crate.

mod audit_lane;
mod change;
mod conform;
mod conform_adversary;
mod declared_lifecycle_adversary;
mod graph;
mod graph_adversary;
mod kpis;
mod kpis_adversary;
mod layout;
mod lifecycle;
mod load;
mod load_adversary;
mod load_speed;
mod load_speed_adversary;
mod model;
mod mutation_audit;
mod mutation_audit_adversary;
mod no_network;
mod observe;
mod observe_adversary;
mod pack_manifest;
mod pack_manifest_adversary;
mod pack_tool;
mod pack_tool_adversary;
mod policy;
mod policy_adversary;
mod project;
mod project_adversary;
mod resolve;
mod spec_design;
mod spec_diff;
mod spec_diff_adversary;
mod spec_layers_adversary;
mod spec_review_fixes_adversary;
