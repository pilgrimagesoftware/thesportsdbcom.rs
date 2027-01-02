//! The API client.

use std::fmt;

use reqwest::{redirect::Policy, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::Value;
use url::Url;

use crate::{constants, models::LiveScore, Error};

const MESSAGE_LIMIT: usize = 200;

/// A TheSportsDB client bound to one API key.
///
/// The key is always supplied by the caller; the library never reads the
/// environment. Redirects are not followed, so the key is never forwarded to
/// another host.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), thesportsdbcom::Error> {
/// // "123" is TheSportsDB's public free-tier key.
/// let client = thesportsdbcom::Client::new("123")?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base: Url,
    key: String,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base", &self.base.as_str())
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Creates a client for the public API.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidApiKey`] if the key is empty or not ASCII alphanumeric.
    pub fn new(api_key: impl Into<String>) -> Result<Self, Error> {
        Self::with_base_url(api_key, constants::API_BASE_URL)
    }

    /// Creates a client for another server, such as a local mock. The URL is
    /// the part before `v1/json/{key}/`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidApiKey`] for a bad key, [`Error::Url`] for a bad URL.
    pub fn with_base_url(api_key: impl Into<String>, base_url: &str) -> Result<Self, Error> {
        let key = api_key.into();
        // The key becomes a path segment, so reject anything that could change the path.
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(Error::InvalidApiKey);
        }

        let mut base = Url::parse(base_url)?;
        if !base.path().ends_with('/') {
            base.set_path(&format!("{}/", base.path()));
        }

        let http = reqwest::Client::builder()
            .user_agent(constants::USER_AGENT)
            .timeout(constants::REQUEST_TIMEOUT)
            .redirect(Policy::none())
            .build()?;

        Ok(Self { http, base, key })
    }

    pub(crate) async fn list<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
        envelope: &str,
    ) -> Result<Vec<T>, Error> {
        let mut url = self.base.join(&format!("v1/json/{}/{path}", self.key))?;
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }

        send(self.http.get(url), envelope).await
    }

    pub(crate) async fn first<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
        envelope: &str,
    ) -> Result<Option<T>, Error> {
        let items = self.list(path, query, envelope).await?;

        Ok(items.into_iter().next())
    }

    pub(crate) async fn livescore(&self, sport: &str) -> Result<Vec<LiveScore>, Error> {
        let mut url = self.base.join("v2/json/livescore/")?;
        if let Ok(mut segments) = url.path_segments_mut() {
            segments.pop_if_empty().push(sport);
        }
        let request = self
            .http
            .get(url)
            .header(constants::API_KEY_HEADER, &self.key);

        send(request, "livescore").await
    }
}

/// Sends a request and unwraps the `{"<envelope>": [...] | null}` response.
async fn send<T: DeserializeOwned>(
    request: RequestBuilder,
    envelope: &str,
) -> Result<Vec<T>, Error> {
    let response = request.send().await?;
    let status = response.status();
    let body = response.text().await?;
    let api_error = || Error::Api {
        status: status.as_u16(),
        message: body.chars().take(MESSAGE_LIMIT).collect(),
    };

    match status {
        StatusCode::TOO_MANY_REQUESTS => return Err(Error::RateLimited),
        StatusCode::UNAUTHORIZED => return Err(Error::InvalidApiKey),
        // The API reports a bad key as 400 or 403 with a message naming it.
        StatusCode::BAD_REQUEST | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND
            if body.contains("API key") =>
        {
            return Err(Error::InvalidApiKey)
        }
        s if !s.is_success() => return Err(api_error()),
        _ => {}
    }

    let mut value: Value = serde_json::from_str(&body)?;
    let Some(items) = value.get_mut(envelope).map(Value::take) else {
        return Err(api_error());
    };

    Ok(serde_json::from_value::<Option<Vec<T>>>(items)?.unwrap_or_default())
}
