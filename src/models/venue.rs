//! Venues.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::util;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A venue.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Venue {
    /// The `idVenue` field.
    #[serde(rename = "idVenue", deserialize_with = "util::required_number")]
    pub id_venue: i64,
    /// The `idDupe` field.
    #[serde(rename = "idDupe", default, deserialize_with = "util::number")]
    pub id_dupe: Option<i64>,
    /// The `strVenue` field.
    #[serde(rename = "strVenue", default)]
    pub venue: Option<String>,
    /// The `intLoved` field.
    #[serde(rename = "intLoved", default, deserialize_with = "util::number")]
    pub loved: Option<i64>,
    /// The `strVenueAlternate` field.
    #[serde(rename = "strVenueAlternate", default)]
    pub venue_alternate: Option<String>,
    /// The `strVenueSponsor` field.
    #[serde(rename = "strVenueSponsor", default)]
    pub venue_sponsor: Option<String>,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
    /// The `strDescriptionEN` field.
    #[serde(rename = "strDescriptionEN", default)]
    pub description_en: Option<String>,
    /// The `strArchitect` field.
    #[serde(rename = "strArchitect", default)]
    pub architect: Option<String>,
    /// The `intCapacity` field.
    #[serde(rename = "intCapacity", default, deserialize_with = "util::number")]
    pub capacity: Option<i64>,
    /// The `strCost` field.
    #[serde(rename = "strCost", default)]
    pub cost: Option<String>,
    /// The `strCountry` field.
    #[serde(rename = "strCountry", default)]
    pub country: Option<String>,
    /// The `strLocation` field.
    #[serde(rename = "strLocation", default)]
    pub location: Option<String>,
    /// The `strTimezone` field.
    #[serde(rename = "strTimezone", default)]
    pub timezone: Option<String>,
    /// The `intFormedYear` field.
    #[serde(rename = "intFormedYear", default, deserialize_with = "util::number")]
    pub formed_year: Option<i64>,
    /// The `strFanart1` field.
    #[serde(rename = "strFanart1", default)]
    pub fanart1: Option<String>,
    /// The `strFanart2` field.
    #[serde(rename = "strFanart2", default)]
    pub fanart2: Option<String>,
    /// The `strFanart3` field.
    #[serde(rename = "strFanart3", default)]
    pub fanart3: Option<String>,
    /// The `strFanart4` field.
    #[serde(rename = "strFanart4", default)]
    pub fanart4: Option<String>,
    /// The `strThumb` field.
    #[serde(rename = "strThumb", default)]
    pub thumb: Option<String>,
    /// The `strLogo` field.
    #[serde(rename = "strLogo", default)]
    pub logo: Option<String>,
    /// The `strMap` field.
    #[serde(rename = "strMap", default)]
    pub map: Option<String>,
    /// The `strWebsite` field.
    #[serde(rename = "strWebsite", default)]
    pub website: Option<String>,
    /// The `strFacebook` field.
    #[serde(rename = "strFacebook", default)]
    pub facebook: Option<String>,
    /// The `strInstagram` field.
    #[serde(rename = "strInstagram", default)]
    pub instagram: Option<String>,
    /// The `strTwitter` field.
    #[serde(rename = "strTwitter", default)]
    pub twitter: Option<String>,
    /// The `strYoutube` field.
    #[serde(rename = "strYoutube", default)]
    pub youtube: Option<String>,
    /// The `strCreativeCommons` field.
    #[serde(rename = "strCreativeCommons", default)]
    pub creative_commons: Option<String>,
    /// The `strLocked` field.
    #[serde(rename = "strLocked", default)]
    pub locked: Option<String>,
}

#[cfg(feature = "http-client")]
impl Venue {
    /// Gets a venue by ID.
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
    /// let found = thesportsdbcom::models::Venue::get(&client, 16163).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, id: i64) -> Result<Option<Self>, Error> {
        client
            .first(
                constants::LOOKUP_VENUE_PATH,
                &[("id", &id.to_string())],
                "venues",
            )
            .await
    }

    /// Searches venues by name.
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
    /// let found = thesportsdbcom::models::Venue::search(&client, "Wembley").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn search(client: &Client, name: &str) -> Result<Vec<Self>, Error> {
        client
            .list(constants::SEARCH_VENUES_PATH, &[("v", name)], "venues")
            .await
    }
}
