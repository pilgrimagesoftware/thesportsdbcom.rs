//! Events and event results.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::util;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A match or other sporting event.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// The `idEvent` field.
    #[serde(rename = "idEvent", deserialize_with = "util::required_number")]
    pub id_event: i64,
    /// The `idAPIfootball` field.
    #[serde(rename = "idAPIfootball", default)]
    pub id_api_football: Option<String>,
    /// The `strTimestamp` field.
    #[serde(rename = "strTimestamp", default)]
    pub timestamp: Option<String>,
    /// The `strEvent` field.
    #[serde(rename = "strEvent", default)]
    pub event: Option<String>,
    /// The `strEventAlternate` field.
    #[serde(rename = "strEventAlternate", default)]
    pub event_alternate: Option<String>,
    /// The `strFilename` field.
    #[serde(rename = "strFilename", default)]
    pub filename: Option<String>,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
    /// The `idLeague` field.
    #[serde(rename = "idLeague", default, deserialize_with = "util::number")]
    pub id_league: Option<i64>,
    /// The `strLeague` field.
    #[serde(rename = "strLeague", default)]
    pub league: Option<String>,
    /// The `strLeagueBadge` field.
    #[serde(rename = "strLeagueBadge", default)]
    pub league_badge: Option<String>,
    /// The `strSeason` field.
    #[serde(rename = "strSeason", default)]
    pub season: Option<String>,
    /// The `strDescriptionEN` field.
    #[serde(rename = "strDescriptionEN", default)]
    pub description_en: Option<String>,
    /// The `strHomeTeam` field.
    #[serde(rename = "strHomeTeam", default)]
    pub home_team: Option<String>,
    /// The `strAwayTeam` field.
    #[serde(rename = "strAwayTeam", default)]
    pub away_team: Option<String>,
    /// The `intHomeScore` field.
    #[serde(rename = "intHomeScore", default, deserialize_with = "util::number")]
    pub home_score: Option<i64>,
    /// The `intHomeScoreExtra` field.
    #[serde(
        rename = "intHomeScoreExtra",
        default,
        deserialize_with = "util::number"
    )]
    pub home_score_extra: Option<i64>,
    /// The `intAwayScoreExtra` field.
    #[serde(
        rename = "intAwayScoreExtra",
        default,
        deserialize_with = "util::number"
    )]
    pub away_score_extra: Option<i64>,
    /// The `intRound` field.
    #[serde(rename = "intRound", default, deserialize_with = "util::number")]
    pub round: Option<i64>,
    /// The `intAwayScore` field.
    #[serde(rename = "intAwayScore", default, deserialize_with = "util::number")]
    pub away_score: Option<i64>,
    /// The `intSpectators` field.
    #[serde(rename = "intSpectators", default, deserialize_with = "util::number")]
    pub spectators: Option<i64>,
    /// The `strOfficial` field.
    #[serde(rename = "strOfficial", default)]
    pub official: Option<String>,
    /// The `strWeather` field.
    #[serde(rename = "strWeather", default)]
    pub weather: Option<String>,
    /// The `dateEvent` field.
    #[serde(rename = "dateEvent", default)]
    pub date_event: Option<String>,
    /// The `dateEventLocal` field.
    #[serde(rename = "dateEventLocal", default)]
    pub date_event_local: Option<String>,
    /// The `strTime` field.
    #[serde(rename = "strTime", default)]
    pub time: Option<String>,
    /// The `strTimeLocal` field.
    #[serde(rename = "strTimeLocal", default)]
    pub time_local: Option<String>,
    /// The `strGroup` field.
    #[serde(rename = "strGroup", default)]
    pub group: Option<String>,
    /// The `idHomeTeam` field.
    #[serde(rename = "idHomeTeam", default, deserialize_with = "util::number")]
    pub id_home_team: Option<i64>,
    /// The `strHomeTeamBadge` field.
    #[serde(rename = "strHomeTeamBadge", default)]
    pub home_team_badge: Option<String>,
    /// The `idAwayTeam` field.
    #[serde(rename = "idAwayTeam", default, deserialize_with = "util::number")]
    pub id_away_team: Option<i64>,
    /// The `strAwayTeamBadge` field.
    #[serde(rename = "strAwayTeamBadge", default)]
    pub away_team_badge: Option<String>,
    /// The `intScore` field.
    #[serde(rename = "intScore", default, deserialize_with = "util::number")]
    pub score: Option<i64>,
    /// The `intScoreVotes` field.
    #[serde(rename = "intScoreVotes", default, deserialize_with = "util::number")]
    pub score_votes: Option<i64>,
    /// The `strResult` field.
    #[serde(rename = "strResult", default)]
    pub result: Option<String>,
    /// The `idVenue` field.
    #[serde(rename = "idVenue", default, deserialize_with = "util::number")]
    pub id_venue: Option<i64>,
    /// The `strVenue` field.
    #[serde(rename = "strVenue", default)]
    pub venue: Option<String>,
    /// The `strCountry` field.
    #[serde(rename = "strCountry", default)]
    pub country: Option<String>,
    /// The `strCity` field.
    #[serde(rename = "strCity", default)]
    pub city: Option<String>,
    /// The `strPoster` field.
    #[serde(rename = "strPoster", default)]
    pub poster: Option<String>,
    /// The `strSquare` field.
    #[serde(rename = "strSquare", default)]
    pub square: Option<String>,
    /// The `strFanart` field.
    #[serde(rename = "strFanart", default)]
    pub fanart: Option<String>,
    /// The `strThumb` field.
    #[serde(rename = "strThumb", default)]
    pub thumb: Option<String>,
    /// The `strThumbAlternate` field.
    #[serde(rename = "strThumbAlternate", default)]
    pub thumb_alternate: Option<String>,
    /// The `strBanner` field.
    #[serde(rename = "strBanner", default)]
    pub banner: Option<String>,
    /// The `strMap` field.
    #[serde(rename = "strMap", default)]
    pub map: Option<String>,
    /// The `strTweet1` field.
    #[serde(rename = "strTweet1", default)]
    pub tweet1: Option<String>,
    /// The `strVideo` field.
    #[serde(rename = "strVideo", default)]
    pub video: Option<String>,
    /// The `strStatus` field.
    #[serde(rename = "strStatus", default)]
    pub status: Option<String>,
    /// The `strPostponed` field.
    #[serde(rename = "strPostponed", default)]
    pub postponed: Option<String>,
    /// The `strLocked` field.
    #[serde(rename = "strLocked", default)]
    pub locked: Option<String>,
}

impl Event {
    /// The event date, or `None` if absent or not a real date.
    #[must_use]
    pub fn date(&self) -> Option<NaiveDate> {
        util::date(self.date_event.as_deref())
    }
}

#[cfg(feature = "http-client")]
impl Event {
    /// Gets an event by ID.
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
    /// let found = thesportsdbcom::models::Event::get(&client, 441613).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, id: i64) -> Result<Option<Self>, Error> {
        client
            .first(
                constants::LOOKUP_EVENT_PATH,
                &[("id", &id.to_string())],
                "events",
            )
            .await
    }

    /// Lists the events of a league season.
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
    /// let found = thesportsdbcom::models::Event::season(&client, 4328, "2023-2024").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn season(client: &Client, league_id: i64, season: &str) -> Result<Vec<Self>, Error> {
        client
            .list(
                constants::SEASON_EVENTS_PATH,
                &[("id", &league_id.to_string()), ("s", season)],
                "events",
            )
            .await
    }

    /// Lists the upcoming events of a league.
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
    /// let found = thesportsdbcom::models::Event::next(&client, 4328).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn next(client: &Client, league_id: i64) -> Result<Vec<Self>, Error> {
        client
            .list(
                constants::NEXT_LEAGUE_EVENTS_PATH,
                &[("id", &league_id.to_string())],
                "events",
            )
            .await
    }

    /// Lists the most recent events of a league.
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
    /// let found = thesportsdbcom::models::Event::previous(&client, 4328).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn previous(client: &Client, league_id: i64) -> Result<Vec<Self>, Error> {
        client
            .list(
                constants::PAST_LEAGUE_EVENTS_PATH,
                &[("id", &league_id.to_string())],
                "events",
            )
            .await
    }

    /// Searches events by name, such as `"Arsenal_vs_Chelsea"`.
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
    /// let found = thesportsdbcom::models::Event::search(&client, "Arsenal_vs_Chelsea").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn search(client: &Client, name: &str) -> Result<Vec<Self>, Error> {
        client
            .list(constants::SEARCH_EVENTS_PATH, &[("e", name)], "event")
            .await
    }
}

/// One participant's result in an event.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventResult {
    /// The `idResult` field.
    #[serde(rename = "idResult", default, deserialize_with = "util::number")]
    pub id_result: Option<i64>,
    /// The `idPlayer` field.
    #[serde(rename = "idPlayer", default, deserialize_with = "util::number")]
    pub id_player: Option<i64>,
    /// The `strPlayer` field.
    #[serde(rename = "strPlayer", default)]
    pub player: Option<String>,
    /// The `idTeam` field.
    #[serde(rename = "idTeam", default, deserialize_with = "util::number")]
    pub id_team: Option<i64>,
    /// The `idEvent` field.
    #[serde(rename = "idEvent", default, deserialize_with = "util::number")]
    pub id_event: Option<i64>,
    /// The `strEvent` field.
    #[serde(rename = "strEvent", default)]
    pub event: Option<String>,
    /// The `strResult` field.
    #[serde(rename = "strResult", default)]
    pub result: Option<String>,
    /// The `intPosition` field.
    #[serde(rename = "intPosition", default, deserialize_with = "util::number")]
    pub position: Option<i64>,
    /// The `intPoints` field.
    #[serde(rename = "intPoints", default, deserialize_with = "util::number")]
    pub points: Option<f64>,
    /// The `strDetail` field.
    #[serde(rename = "strDetail", default)]
    pub detail: Option<String>,
    /// The `dateEvent` field.
    #[serde(rename = "dateEvent", default)]
    pub date_event: Option<String>,
    /// The `strSeason` field.
    #[serde(rename = "strSeason", default)]
    pub season: Option<String>,
    /// The `strCountry` field.
    #[serde(rename = "strCountry", default)]
    pub country: Option<String>,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
}

#[cfg(feature = "http-client")]
impl EventResult {
    /// Lists the results of an event.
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
    /// let found = thesportsdbcom::models::EventResult::list(&client, 652890).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client, event_id: i64) -> Result<Vec<Self>, Error> {
        client
            .list(
                constants::EVENT_RESULTS_PATH,
                &[("id", &event_id.to_string())],
                "results",
            )
            .await
    }
}
