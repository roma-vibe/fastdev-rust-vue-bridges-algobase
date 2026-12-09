//! What can go wrong when calling the provider.

use serde::Deserialize;

/// Error of an algobase call.
#[derive(Debug, thiserror::Error)]
pub enum AlgobaseError {
    /// The settings are missing or invalid (see `AlgobaseConfig`).
    #[error("algobase is not configured: {0}")]
    Config(String),
    /// The provider could not be reached, timed out or broke the connection.
    #[error("algobase request failed: {0}")]
    Transport(#[from] reqwest::Error),
    /// The provider answered with an error: `{"error": {"code", "message"}}`, e.g. 400
    /// `bad_request` (invalid item, unknown field), 401 (bad key), 404 (unknown project or
    /// algorithm), 409 `conflict` (no ready model, or a stale one: refit).
    #[error("algobase answered {status} {code}: {message}")]
    Api {
        status: u16,
        code: String,
        message: String,
    },
    /// The provider answered 2xx with a body this client cannot read.
    #[error("algobase sent an unreadable response: {0}")]
    Decode(String),
}

impl AlgobaseError {
    /// The HTTP status of an [`AlgobaseError::Api`] error.
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api { status, .. } => Some(*status),
            Self::Transport(err) => err.status().map(|s| s.as_u16()),
            Self::Config(_) | Self::Decode(_) => None,
        }
    }

    /// True for 409 `conflict`: no ready model of the task, or the model is stale (refit).
    #[must_use]
    pub fn needs_model(&self) -> bool {
        matches!(self, Self::Api { status: 409, .. })
    }

    /// Builds the error of a non-2xx answer from its status and body.
    pub(crate) fn from_response(status: u16, body: &str) -> Self {
        #[derive(Deserialize)]
        struct Envelope {
            error: Detail,
        }
        #[derive(Deserialize)]
        struct Detail {
            code: String,
            message: String,
        }
        match serde_json::from_str::<Envelope>(body) {
            Ok(Envelope { error }) => Self::Api {
                status,
                code: error.code,
                message: error.message,
            },
            Err(_) => Self::Api {
                status,
                code: format!("http_{status}"),
                message: body.chars().take(200).collect(),
            },
        }
    }
}
