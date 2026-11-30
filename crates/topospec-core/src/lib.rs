//! TopoSpec core: the model, resolver, graph, policy and conformance of an ecosystem topology.
//!
//! The core does no network IO. Adapters that discover or project live outside it.

pub mod change;
pub mod conform;
pub mod graph;
pub mod load;
pub mod model;
pub mod observe;
pub mod policy;
pub mod resolve;
mod yaml_tag;
