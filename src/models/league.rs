//! Leagues.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::util;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A league. [`League::list`] fills only a few of these fields.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct League {
    /// The `idLeague` field.
    #[serde(rename = "idLeague", deserialize_with = "util::required_number")]
    pub id_league: i64,
    /// The `idAPIfootball` field.
    #[serde(rename = "idAPIfootball", default)]
    pub id_api_football: Option<String>,
    /// The `idAPIfootballv3` field.
    #[serde(rename = "idAPIfootballv3", default)]
    pub id_api_football_v3: Option<String>,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
    /// The `strLeague` field.
    #[serde(rename = "strLeague", default)]
    pub league: Option<String>,
    /// The `strLeagueAlternate` field.
    #[serde(rename = "strLeagueAlternate", default)]
    pub league_alternate: Option<String>,
    /// The `intDivision` field.
    #[serde(rename = "intDivision", default, deserialize_with = "util::number")]
    pub division: Option<i64>,
    /// The `idCup` field.
    #[serde(rename = "idCup", default, deserialize_with = "util::number")]
    pub id_cup: Option<i64>,
    /// The `strCurrentSeason` field.
    #[serde(rename = "strCurrentSeason", default)]
    pub current_season: Option<String>,
    /// The `intFormedYear` field.
    #[serde(rename = "intFormedYear", default, deserialize_with = "util::number")]
    pub formed_year: Option<i64>,
    /// The `dateFirstEvent` field.
    #[serde(rename = "dateFirstEvent", default)]
    pub date_first_event: Option<String>,
    /// The `strGender` field.
    #[serde(rename = "strGender", default)]
    pub gender: Option<String>,
    /// The `strCountry` field.
    #[serde(rename = "strCountry", default)]
    pub country: Option<String>,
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
    /// The `strRSS` field.
    #[serde(rename = "strRSS", default)]
    pub rss: Option<String>,
    /// The `strDescriptionEN` field.
    #[serde(rename = "strDescriptionEN", default)]
    pub description_en: Option<String>,
    /// The `strDescriptionDE` field.
    #[serde(rename = "strDescriptionDE", default)]
    pub description_de: Option<String>,
    /// The `strDescriptionFR` field.
    #[serde(rename = "strDescriptionFR", default)]
    pub description_fr: Option<String>,
    /// The `strDescriptionIT` field.
    #[serde(rename = "strDescriptionIT", default)]
    pub description_it: Option<String>,
    /// The `strDescriptionCN` field.
    #[serde(rename = "strDescriptionCN", default)]
    pub description_cn: Option<String>,
    /// The `strDescriptionJP` field.
    #[serde(rename = "strDescriptionJP", default)]
    pub description_jp: Option<String>,
    /// The `strDescriptionRU` field.
    #[serde(rename = "strDescriptionRU", default)]
    pub description_ru: Option<String>,
    /// The `strDescriptionES` field.
    #[serde(rename = "strDescriptionES", default)]
    pub description_es: Option<String>,
    /// The `strDescriptionPT` field.
    #[serde(rename = "strDescriptionPT", default)]
    pub description_pt: Option<String>,
    /// The `strDescriptionSE` field.
    #[serde(rename = "strDescriptionSE", default)]
    pub description_se: Option<String>,
    /// The `strDescriptionNL` field.
    #[serde(rename = "strDescriptionNL", default)]
    pub description_nl: Option<String>,
    /// The `strDescriptionHU` field.
    #[serde(rename = "strDescriptionHU", default)]
    pub description_hu: Option<String>,
    /// The `strDescriptionNO` field.
    #[serde(rename = "strDescriptionNO", default)]
    pub description_no: Option<String>,
    /// The `strDescriptionPL` field.
    #[serde(rename = "strDescriptionPL", default)]
    pub description_pl: Option<String>,
    /// The `strDescriptionGR` field.
    #[serde(rename = "strDescriptionGR", default)]
    pub description_gr: Option<String>,
    /// The `strDescriptionIL` field.
    #[serde(rename = "strDescriptionIL", default)]
    pub description_il: Option<String>,
    /// The `strTvRights` field.
    #[serde(rename = "strTvRights", default)]
    pub tv_rights: Option<String>,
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
    /// The `strBanner` field.
    #[serde(rename = "strBanner", default)]
    pub banner: Option<String>,
    /// The `strBadge` field.
    #[serde(rename = "strBadge", default)]
    pub badge: Option<String>,
    /// The `strLogo` field.
    #[serde(rename = "strLogo", default)]
    pub logo: Option<String>,
    /// The `strPoster` field.
    #[serde(rename = "strPoster", default)]
    pub poster: Option<String>,
    /// The `strTrophy` field.
    #[serde(rename = "strTrophy", default)]
    pub trophy: Option<String>,
    /// The `strNaming` field.
    #[serde(rename = "strNaming", default)]
    pub naming: Option<String>,
    /// The `strComplete` field.
    #[serde(rename = "strComplete", default)]
    pub complete: Option<String>,
    /// The `strLocked` field.
    #[serde(rename = "strLocked", default)]
    pub locked: Option<String>,
}

#[cfg(feature = "http-client")]
impl League {
    /// Lists leagues.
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
    /// let found = thesportsdbcom::models::League::list(&client).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(client: &Client) -> Result<Vec<Self>, Error> {
        client
            .list(constants::ALL_LEAGUES_PATH, &[], "leagues")
            .await
    }

    /// Gets a league by ID.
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
    /// let found = thesportsdbcom::models::League::get(&client, 4328).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, id: i64) -> Result<Option<Self>, Error> {
        client
            .first(
                constants::LOOKUP_LEAGUE_PATH,
                &[("id", &id.to_string())],
                "leagues",
            )
            .await
    }
}
