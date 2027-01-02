//! League tables.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::util;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// One row of a league table.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    /// The `idStanding` field.
    #[serde(rename = "idStanding", default, deserialize_with = "util::number")]
    pub id_standing: Option<i64>,
    /// The `intRank` field.
    #[serde(rename = "intRank", default, deserialize_with = "util::number")]
    pub rank: Option<i64>,
    /// The `idTeam` field.
    #[serde(rename = "idTeam", default, deserialize_with = "util::number")]
    pub id_team: Option<i64>,
    /// The `strTeam` field.
    #[serde(rename = "strTeam", default)]
    pub team: Option<String>,
    /// The `strBadge` field.
    #[serde(rename = "strBadge", default)]
    pub badge: Option<String>,
    /// The `idLeague` field.
    #[serde(rename = "idLeague", default, deserialize_with = "util::number")]
    pub id_league: Option<i64>,
    /// The `strLeague` field.
    #[serde(rename = "strLeague", default)]
    pub league: Option<String>,
    /// The `strSeason` field.
    #[serde(rename = "strSeason", default)]
    pub season: Option<String>,
    /// The `strGroup` field.
    #[serde(rename = "strGroup", default)]
    pub group: Option<String>,
    /// The `strForm` field.
    #[serde(rename = "strForm", default)]
    pub form: Option<String>,
    /// The `strDescription` field.
    #[serde(rename = "strDescription", default)]
    pub description: Option<String>,
    /// The `intPlayed` field.
    #[serde(rename = "intPlayed", default, deserialize_with = "util::number")]
    pub played: Option<i64>,
    /// The `intWin` field.
    #[serde(rename = "intWin", default, deserialize_with = "util::number")]
    pub win: Option<i64>,
    /// The `intLoss` field.
    #[serde(rename = "intLoss", default, deserialize_with = "util::number")]
    pub loss: Option<i64>,
    /// The `intDraw` field.
    #[serde(rename = "intDraw", default, deserialize_with = "util::number")]
    pub draw: Option<i64>,
    /// The `intGoalsFor` field.
    #[serde(rename = "intGoalsFor", default, deserialize_with = "util::number")]
    pub goals_for: Option<i64>,
    /// The `intGoalsAgainst` field.
    #[serde(rename = "intGoalsAgainst", default, deserialize_with = "util::number")]
    pub goals_against: Option<i64>,
    /// The `intGoalDifference` field.
    #[serde(
        rename = "intGoalDifference",
        default,
        deserialize_with = "util::number"
    )]
    pub goal_difference: Option<i64>,
    /// The `intPoints` field.
    #[serde(rename = "intPoints", default, deserialize_with = "util::number")]
    pub points: Option<i64>,
    /// The `dateUpdated` field.
    #[serde(rename = "dateUpdated", default)]
    pub date_updated: Option<String>,
}

#[cfg(feature = "http-client")]
impl Standing {
    /// Gets the league table for a season such as `"2023-2024"`.
    /// The API only serves tables for featured soccer leagues.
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
    /// let found = thesportsdbcom::models::Standing::list(&client, 4328, "2023-2024").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, league_id: i64, season: &str) -> Result<Vec<Self>, Error> {
        client
            .list(
                constants::LOOKUP_TABLE_PATH,
                &[("l", &league_id.to_string()), ("s", season)],
                "table",
            )
            .await
    }
}
