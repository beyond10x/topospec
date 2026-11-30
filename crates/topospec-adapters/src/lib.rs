//! TopoSpec discovery adapters (design § 10.2, § 12.1 "Discovery"). The network IO lives here,
//! never in `topospec-core`: an adapter reads a host's API through a [`http::Transport`] and
//! returns observations in the core's record (`topospec_core::observe`).
//!
//! A transport is live (HTTPS, optionally recording every response) or a replay of a recording,
//! which makes no network request; the tests use replays only.

#![forbid(unsafe_code)]

pub mod cargo;
pub mod clock;
pub mod github;
pub mod http;
