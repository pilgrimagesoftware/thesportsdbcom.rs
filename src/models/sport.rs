//! Sports.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::util;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A sport.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sport {
    /// The `idSport` field.
    #[serde(rename = "idSport", deserialize_with = "util::required_number")]
    pub id_sport: i64,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
    /// The `strFormat` field.
    #[serde(rename = "strFormat", default)]
    pub format: Option<String>,
    /// The `strSportThumb` field.
    #[serde(rename = "strSportThumb", default)]
    pub sport_thumb: Option<String>,
    /// The `strSportThumbBW` field.
    #[serde(rename = "strSportThumbBW", default)]
    pub sport_thumb_bw: Option<String>,
    /// The `strSportIconGreen` field.
    #[serde(rename = "strSportIconGreen", default)]
    pub sport_icon_green: Option<String>,
    /// The `strSportDescription` field.
    #[serde(rename = "strSportDescription", default)]
    pub sport_description: Option<String>,
}

#[cfg(feature = "http-client")]
impl Sport {
    /// Lists all sports.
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
    /// let found = thesportsdbcom::models::Sport::list(&client).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client) -> Result<Vec<Self>, Error> {
        client.list(constants::ALL_SPORTS_PATH, &[], "sports").await
    }
}
