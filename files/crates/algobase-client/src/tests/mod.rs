//! Tests: the provider is replaced by a `wiremock` server.

mod calls;
mod config;
mod errors;
mod warnings;

use wiremock::MockServer;

use crate::{AlgobaseClient, AlgobaseConfig};

pub const KEY: &str = "sk-test-key";
pub const PROJECT: &str = "p-1";

/// A client of project `p-1` at the mock server.
pub fn client(server: &MockServer) -> AlgobaseClient {
    let config = AlgobaseConfig::new(&server.uri(), KEY, PROJECT).unwrap();
    AlgobaseClient::new(config, reqwest::Client::new())
}
