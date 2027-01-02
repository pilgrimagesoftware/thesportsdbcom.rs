//! Teams.

use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::util;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A team.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Team {
    /// The `idTeam` field.
    #[serde(rename = "idTeam", deserialize_with = "util::required_number")]
    pub id_team: i64,
    /// The `idESPN` field.
    #[serde(rename = "idESPN", default)]
    pub id_espn: Option<String>,
    /// The `idAPIfootball` field.
    #[serde(rename = "idAPIfootball", default)]
    pub id_api_football: Option<String>,
    /// The `intLoved` field.
    #[serde(rename = "intLoved", default, deserialize_with = "util::number")]
    pub loved: Option<i64>,
    /// The `strTeam` field.
    #[serde(rename = "strTeam", default)]
    pub team: Option<String>,
    /// The `strTeamAlternate` field.
    #[serde(rename = "strTeamAlternate", default)]
    pub team_alternate: Option<String>,
    /// The `strTeamShort` field.
    #[serde(rename = "strTeamShort", default)]
    pub team_short: Option<String>,
    /// The `intFormedYear` field.
    #[serde(rename = "intFormedYear", default, deserialize_with = "util::number")]
    pub formed_year: Option<i64>,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
    /// The `strLeague` field.
    #[serde(rename = "strLeague", default)]
    pub league: Option<String>,
    /// The `idLeague` field.
    #[serde(rename = "idLeague", default, deserialize_with = "util::number")]
    pub id_league: Option<i64>,
    /// The `strLeague2` field.
    #[serde(rename = "strLeague2", default)]
    pub league2: Option<String>,
    /// The `idLeague2` field.
    #[serde(rename = "idLeague2", default, deserialize_with = "util::number")]
    pub id_league2: Option<i64>,
    /// The `strLeague3` field.
    #[serde(rename = "strLeague3", default)]
    pub league3: Option<String>,
    /// The `idLeague3` field.
    #[serde(rename = "idLeague3", default, deserialize_with = "util::number")]
    pub id_league3: Option<i64>,
    /// The `strLeague4` field.
    #[serde(rename = "strLeague4", default)]
    pub league4: Option<String>,
    /// The `idLeague4` field.
    #[serde(rename = "idLeague4", default, deserialize_with = "util::number")]
    pub id_league4: Option<i64>,
    /// The `strLeague5` field.
    #[serde(rename = "strLeague5", default)]
    pub league5: Option<String>,
    /// The `idLeague5` field.
    #[serde(rename = "idLeague5", default, deserialize_with = "util::number")]
    pub id_league5: Option<i64>,
    /// The `strLeague6` field.
    #[serde(rename = "strLeague6", default)]
    pub league6: Option<String>,
    /// The `idLeague6` field.
    #[serde(rename = "idLeague6", default, deserialize_with = "util::number")]
    pub id_league6: Option<i64>,
    /// The `strLeague7` field.
    #[serde(rename = "strLeague7", default)]
    pub league7: Option<String>,
    /// The `idLeague7` field.
    #[serde(rename = "idLeague7", default, deserialize_with = "util::number")]
    pub id_league7: Option<i64>,
    /// The `strDivision` field.
    #[serde(rename = "strDivision", default)]
    pub division: Option<String>,
    /// The `idVenue` field.
    #[serde(rename = "idVenue", default, deserialize_with = "util::number")]
    pub id_venue: Option<i64>,
    /// The `strStadium` field.
    #[serde(rename = "strStadium", default)]
    pub stadium: Option<String>,
    /// The `strKeywords` field.
    #[serde(rename = "strKeywords", default)]
    pub keywords: Option<String>,
    /// The `strRSS` field.
    #[serde(rename = "strRSS", default)]
    pub rss: Option<String>,
    /// The `strLocation` field.
    #[serde(rename = "strLocation", default)]
    pub location: Option<String>,
    /// The `strWebsite` field.
    #[serde(rename = "strWebsite", default)]
    pub website: Option<String>,
    /// The `strFacebook` field.
    #[serde(rename = "strFacebook", default)]
    pub facebook: Option<String>,
    /// The `strTwitter` field.
    #[serde(rename = "strTwitter", default)]
    pub twitter: Option<String>,
    /// The `strInstagram` field.
    #[serde(rename = "strInstagram", default)]
    pub instagram: Option<String>,
    /// The `strDescriptionEN` field.
    #[serde(rename = "strDescriptionEN", default)]
    pub description_en: Option<String>,
    /// The `strDescriptionDE` field.
    #[serde(rename = "strDescriptionDE", default)]
    pub description_de: Option<String>,
    /// The `strDescriptionFR` field.
    #[serde(rename = "strDescriptionFR", default)]
    pub description_fr: Option<String>,
    /// The `strDescriptionCN` field.
    #[serde(rename = "strDescriptionCN", default)]
    pub description_cn: Option<String>,
    /// The `strDescriptionIT` field.
    #[serde(rename = "strDescriptionIT", default)]
    pub description_it: Option<String>,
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
    /// The `strDescriptionIL` field.
    #[serde(rename = "strDescriptionIL", default)]
    pub description_il: Option<String>,
    /// The `strDescriptionPL` field.
    #[serde(rename = "strDescriptionPL", default)]
    pub description_pl: Option<String>,
    /// The `strDescriptionGR` field.
    #[serde(rename = "strDescriptionGR", default)]
    pub description_gr: Option<String>,
    /// The `strColour1` field.
    #[serde(rename = "strColour1", default)]
    pub colour1: Option<String>,
    /// The `strColour2` field.
    #[serde(rename = "strColour2", default)]
    pub colour2: Option<String>,
    /// The `strColour3` field.
    #[serde(rename = "strColour3", default)]
    pub colour3: Option<String>,
    /// The `strGender` field.
    #[serde(rename = "strGender", default)]
    pub gender: Option<String>,
    /// The `strCountry` field.
    #[serde(rename = "strCountry", default)]
    pub country: Option<String>,
    /// The `strBadge` field.
    #[serde(rename = "strBadge", default)]
    pub badge: Option<String>,
    /// The `strLogo` field.
    #[serde(rename = "strLogo", default)]
    pub logo: Option<String>,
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
    /// The `strEquipment` field.
    #[serde(rename = "strEquipment", default)]
    pub equipment: Option<String>,
    /// The `strYoutube` field.
    #[serde(rename = "strYoutube", default)]
    pub youtube: Option<String>,
    /// The `strLocked` field.
    #[serde(rename = "strLocked", default)]
    pub locked: Option<String>,
}

#[cfg(feature = "http-client")]
impl Team {
    /// Gets a team by ID.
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
    /// let found = thesportsdbcom::models::Team::get(&client, 133604).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, id: i64) -> Result<Option<Self>, Error> {
        client
            .first(
                constants::LOOKUP_TEAM_PATH,
                &[("id", &id.to_string())],
                "teams",
            )
            .await
    }

    /// Searches teams by name.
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
    /// let found = thesportsdbcom::models::Team::search(&client, "Arsenal").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn search(client: &Client, name: &str) -> Result<Vec<Self>, Error> {
        client
            .list(constants::SEARCH_TEAMS_PATH, &[("t", name)], "teams")
            .await
    }
}
