//! TopoSpec core: the model, resolver, graph, policy and conformance of an ecosystem topology.
//!
//! The core does no network IO. Adapters that discover or project live outside it.

#![forbid(unsafe_code)]

pub mod approval;
pub mod change;
pub mod conform;
pub mod graph;
pub mod lifecycle;
pub mod load;
pub mod model;
pub mod observe;
pub mod policy;
pub mod project;
pub mod resolve;
mod yaml_tag;
