//! The one integration-test binary of `topospec-adapters`. Every test replays recorded responses
//! from `fixtures/adapters/`; none makes a network request.

mod cargo;
mod cargo_adversary;
mod clock;
mod github;
mod github_adversary;
mod http;
