//! Live scores (premium, v2 API).

use serde::{Deserialize, Serialize};

use crate::util;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// The live score of an event in progress.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveScore {
    /// The `idLiveScore` field.
    #[serde(rename = "idLiveScore", default, deserialize_with = "util::number")]
    pub id_live_score: Option<i64>,
    /// The `idEvent` field.
    #[serde(rename = "idEvent", default, deserialize_with = "util::number")]
    pub id_event: Option<i64>,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
    /// The `idLeague` field.
    #[serde(rename = "idLeague", default, deserialize_with = "util::number")]
    pub id_league: Option<i64>,
    /// The `strLeague` field.
    #[serde(rename = "strLeague", default)]
    pub league: Option<String>,
    /// The `idHomeTeam` field.
    #[serde(rename = "idHomeTeam", default, deserialize_with = "util::number")]
    pub id_home_team: Option<i64>,
    /// The `idAwayTeam` field.
    #[serde(rename = "idAwayTeam", default, deserialize_with = "util::number")]
    pub id_away_team: Option<i64>,
    /// The `strHomeTeam` field.
    #[serde(rename = "strHomeTeam", default)]
    pub home_team: Option<String>,
    /// The `strAwayTeam` field.
    #[serde(rename = "strAwayTeam", default)]
    pub away_team: Option<String>,
    /// The `strHomeTeamBadge` field.
    #[serde(rename = "strHomeTeamBadge", default)]
    pub home_team_badge: Option<String>,
    /// The `strAwayTeamBadge` field.
    #[serde(rename = "strAwayTeamBadge", default)]
    pub away_team_badge: Option<String>,
    /// The `intHomeScore` field.
    #[serde(rename = "intHomeScore", default, deserialize_with = "util::number")]
    pub home_score: Option<i64>,
    /// The `intAwayScore` field.
    #[serde(rename = "intAwayScore", default, deserialize_with = "util::number")]
    pub away_score: Option<i64>,
    /// The `intEventScore` field.
    #[serde(rename = "intEventScore", default, deserialize_with = "util::number")]
    pub event_score: Option<i64>,
    /// The `intEventScoreTotal` field.
    #[serde(
        rename = "intEventScoreTotal",
        default,
        deserialize_with = "util::number"
    )]
    pub event_score_total: Option<i64>,
    /// The `strStatus` field.
    #[serde(rename = "strStatus", default)]
    pub status: Option<String>,
    /// The `strProgress` field.
    #[serde(rename = "strProgress", default)]
    pub progress: Option<String>,
    /// The `strEventTime` field.
    #[serde(rename = "strEventTime", default)]
    pub event_time: Option<String>,
    /// The `dateEvent` field.
    #[serde(rename = "dateEvent", default)]
    pub date_event: Option<String>,
    /// The `updated` field.
    #[serde(rename = "updated", default)]
    pub updated: Option<String>,
}

#[cfg(feature = "http-client")]
impl LiveScore {
    /// Lists current live scores for a sport such as `"soccer"`.
    /// Requires a premium key: this is a v2 endpoint.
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
    /// let found = thesportsdbcom::models::LiveScore::list(&client, "soccer").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, sport: &str) -> Result<Vec<Self>, Error> {
        client.livescore(sport).await
    }
}
