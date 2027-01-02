//! League seasons.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A league season.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Season {
    /// The `strSeason` field.
    #[serde(rename = "strSeason", default)]
    pub season: Option<String>,
}

#[cfg(feature = "http-client")]
impl Season {
    /// Lists the seasons of a league.
    ///
    /// # Errors
    ///
    /// Returns [`Error`] if the request or decoding fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run() -> Result<(), thesportsdbcom::Error> {
    /// let client = thesportsdbcom::Client::new("123")?;
    /// let found = thesportsdbcom::models::Season::list(&client, 4328).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, league_id: i64) -> Result<Vec<Self>, Error> {
        client
            .list(
                constants::ALL_SEASONS_PATH,
                &[("id", &league_id.to_string())],
                "seasons",
            )
            .await
    }
}
