//! Crate-wide constants.

/// Default base URL; the API version and key are appended to it.
#[cfg(feature = "http-client")]
pub const API_BASE_URL: &str = "https://www.thesportsdb.com/api/";

#[cfg(feature = "http-client")]
mod http {
    use std::time::Duration;

    pub(crate) const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
    pub(crate) const API_KEY_HEADER: &str = "X-API-KEY";
    pub(crate) const USER_AGENT: &str = concat!("thesportsdbcom-rs/", env!("CARGO_PKG_VERSION"));

    pub(crate) const ALL_SPORTS_PATH: &str = "all_sports.php";
    pub(crate) const ALL_LEAGUES_PATH: &str = "all_leagues.php";
    pub(crate) const ALL_SEASONS_PATH: &str = "search_all_seasons.php";
    pub(crate) const LOOKUP_LEAGUE_PATH: &str = "lookupleague.php";
    pub(crate) const LOOKUP_TABLE_PATH: &str = "lookuptable.php";
    pub(crate) const LOOKUP_TEAM_PATH: &str = "lookupteam.php";
    pub(crate) const LOOKUP_PLAYER_PATH: &str = "lookupplayer.php";
    pub(crate) const LOOKUP_VENUE_PATH: &str = "lookupvenue.php";
    pub(crate) const LOOKUP_EVENT_PATH: &str = "lookupevent.php";
    pub(crate) const SEARCH_TEAMS_PATH: &str = "searchteams.php";
    pub(crate) const SEARCH_PLAYERS_PATH: &str = "searchplayers.php";
    pub(crate) const SEARCH_VENUES_PATH: &str = "searchvenues.php";
    pub(crate) const SEARCH_EVENTS_PATH: &str = "searchevents.php";
    pub(crate) const SEASON_EVENTS_PATH: &str = "eventsseason.php";
    pub(crate) const NEXT_LEAGUE_EVENTS_PATH: &str = "eventsnextleague.php";
    pub(crate) const PAST_LEAGUE_EVENTS_PATH: &str = "eventspastleague.php";
    pub(crate) const EVENT_RESULTS_PATH: &str = "eventresults.php";
}

#[cfg(feature = "http-client")]
pub(crate) use http::*;
