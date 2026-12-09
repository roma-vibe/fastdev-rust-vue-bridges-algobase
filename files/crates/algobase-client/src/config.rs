//! Where the provider is and who the project is there: three `.env` keys.

use std::fmt;
use std::time::Duration;

use reqwest::Url;

use crate::AlgobaseError;

/// Default provider address: an algobase running on this machine.
pub const DEFAULT_URL: &str = "http://localhost:8717";

/// How long one call may take before it fails (uploads of 1000 items included).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// The provider settings. `Debug` never shows the API key.
#[derive(Clone)]
pub struct AlgobaseConfig {
    /// `ALGOBASE_URL`: the provider's base URL (default [`DEFAULT_URL`]).
    pub url: Url,
    /// `ALGOBASE_API_KEY`: a personal API key (`sk-…`) of the provider account. Secret.
    pub api_key: String,
    /// `ALGOBASE_PROJECT`: the project id at the provider (its catalog, events and models).
    pub project: String,
    /// Per-call timeout (default [`DEFAULT_TIMEOUT`]).
    pub timeout: Duration,
}

impl AlgobaseConfig {
    /// Reads the settings with `lookup` (in a service: `|key| ctx.config.var(key)`, which
    /// already treats empty values as absent).
    ///
    /// # Errors
    /// [`AlgobaseError::Config`] when `ALGOBASE_API_KEY` or `ALGOBASE_PROJECT` is missing or
    /// `ALGOBASE_URL` is not an http(s) URL. The message never contains the key.
    pub fn from_lookup<F, S>(lookup: F) -> Result<Self, AlgobaseError>
    where
        F: Fn(&str) -> Option<S>,
        S: AsRef<str>,
    {
        let value = |key: &str| {
            lookup(key)
                .map(|v| v.as_ref().trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        let url = value("ALGOBASE_URL").unwrap_or_else(|| DEFAULT_URL.to_owned());
        let api_key = value("ALGOBASE_API_KEY")
            .ok_or_else(|| AlgobaseError::Config("ALGOBASE_API_KEY is not set".into()))?;
        let project = value("ALGOBASE_PROJECT")
            .ok_or_else(|| AlgobaseError::Config("ALGOBASE_PROJECT is not set".into()))?;
        Self::new(&url, api_key, project)
    }

    /// Settings from values (tests, or a project that keeps them elsewhere).
    ///
    /// # Errors
    /// [`AlgobaseError::Config`] when `url` is not an http(s) URL that can have a path.
    pub fn new(
        url: &str,
        api_key: impl Into<String>,
        project: impl Into<String>,
    ) -> Result<Self, AlgobaseError> {
        let url = Url::parse(url)
            .map_err(|err| AlgobaseError::Config(format!("ALGOBASE_URL is invalid: {err}")))?;
        if !matches!(url.scheme(), "http" | "https") || url.cannot_be_a_base() {
            return Err(AlgobaseError::Config(
                "ALGOBASE_URL must be an http(s) URL".into(),
            ));
        }
        Ok(Self {
            url,
            api_key: api_key.into(),
            project: project.into(),
            timeout: DEFAULT_TIMEOUT,
        })
    }
}

impl fmt::Debug for AlgobaseConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlgobaseConfig")
            .field("url", &self.url.as_str())
            .field("api_key", &"<redacted>")
            .field("project", &self.project)
            .field("timeout", &self.timeout)
            .finish()
    }
}
