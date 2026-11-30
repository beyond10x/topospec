//! The Cargo adapter (design § 10.2): stub for the red run.

use std::fmt;

use serde::{Deserialize, Serialize};
use topospec_core::model::Topology;
use topospec_core::observe::{DependencySource, ObservationSet};

use crate::http::Transport;

pub const ADAPTER: &str = "cargo";
pub const COLLECTOR: &str = concat!("topospec-cargo@", env!("CARGO_PKG_VERSION"));
pub const CONFIDENCE: &str = "exact-manifest";
pub const SCHEMA: &str = "topospec-cargo-evidence/0.1";
pub const READ_KEYS: &[&str] = &[];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    RateLimited { url: String, reset: Option<String> },
    Transport { url: String, message: String },
    Response { url: String, message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{ADAPTER}: {self:?}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub observations: ObservationSet,
    pub coverage: Coverage,
}

impl Evidence {
    pub fn to_json(&self) -> String {
        String::new()
    }

    pub fn from_json(_text: &str) -> Result<Self, String> {
        Err("not implemented".to_string())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    pub systems: Vec<SystemCoverage>,
    pub bindings: Vec<BindingCoverage>,
    pub relationships: Vec<RelationshipCoverage>,
    pub unresolved: Vec<Listed>,
    pub ambiguous: Vec<Listed>,
    pub unexamined: Vec<Listed>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SystemStatus {
    Observed,
    NotObserved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BindingStatus {
    Found,
    BindingNotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RelationshipStatus {
    Observed,
    NotObserved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemCoverage {
    pub system: String,
    pub status: SystemStatus,
    pub reason: Option<String>,
    pub manifests: Vec<String>,
    pub unread: Vec<Unread>,
    pub observations: usize,
    pub internal: usize,
    pub unresolved: usize,
    pub ambiguous: usize,
    pub unexamined: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unread {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindingCoverage {
    pub binding: String,
    pub status: BindingStatus,
    pub revision: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelationshipCoverage {
    pub relationship: String,
    pub status: RelationshipStatus,
    pub observations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub systems: Vec<String>,
    pub path: String,
    pub locator: String,
    pub dependency: String,
    pub source: DependencySource,
    pub conditions: Vec<String>,
    pub targets: Vec<String>,
    pub observation: Option<String>,
    pub reason: String,
}

pub fn trim_for_recording(body: &[u8]) -> Vec<u8> {
    body.to_vec()
}

pub fn discover(
    _topology: &Topology,
    _repositories: &ObservationSet,
    _transport: &mut dyn Transport,
    _observed_at: &str,
) -> Result<Evidence, Error> {
    Err(Error::Response {
        url: String::new(),
        message: "not implemented".to_string(),
    })
}
