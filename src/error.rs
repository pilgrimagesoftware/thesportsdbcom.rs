//! The crate's error type.

/// Errors returned by the network methods.
///
/// Request URLs are stripped from transport errors because they contain the API key.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The API key is empty, malformed, or rejected by the server.
    #[error("invalid API key")]
    InvalidApiKey,
    /// The server answered `429`; the API asks callers to wait a minute.
    #[error("rate limited by TheSportsDB")]
    RateLimited,
    /// The server answered with an error status or an error message.
    #[error("TheSportsDB returned HTTP {status}: {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Start of the response body.
        message: String,
    },
    /// The request could not be sent or the response could not be read.
    #[error("request to TheSportsDB failed: {0}")]
    Transport(#[source] reqwest::Error),
    /// The response body did not match the expected JSON shape.
    #[error("failed to decode TheSportsDB response: {0}")]
    Decode(#[from] serde_json::Error),
    /// The base URL or request URL is not valid.
    #[error("invalid URL: {0}")]
    Url(#[from] url::ParseError),
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Transport(error.without_url())
    }
}
