//! Players.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[cfg(feature = "http-client")]
use crate::constants;
use crate::util;
#[cfg(feature = "http-client")]
use crate::{Client, Error};

/// A player.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    /// The `idPlayer` field.
    #[serde(rename = "idPlayer", deserialize_with = "util::required_number")]
    pub id_player: i64,
    /// The `idTeam` field.
    #[serde(rename = "idTeam", default, deserialize_with = "util::number")]
    pub id_team: Option<i64>,
    /// The `idTeam2` field.
    #[serde(rename = "idTeam2", default, deserialize_with = "util::number")]
    pub id_team2: Option<i64>,
    /// The `idTeamNational` field.
    #[serde(rename = "idTeamNational", default, deserialize_with = "util::number")]
    pub id_team_national: Option<i64>,
    /// The `idAPIfootball` field.
    #[serde(rename = "idAPIfootball", default)]
    pub id_api_football: Option<String>,
    /// The `idPlayerManager` field.
    #[serde(rename = "idPlayerManager", default, deserialize_with = "util::number")]
    pub id_player_manager: Option<i64>,
    /// The `idWikidata` field.
    #[serde(rename = "idWikidata", default)]
    pub id_wikidata: Option<String>,
    /// The `idTransferMkt` field.
    #[serde(rename = "idTransferMkt", default)]
    pub id_transfer_mkt: Option<String>,
    /// The `idFBRef` field.
    #[serde(rename = "idFBRef", default)]
    pub id_fbref: Option<String>,
    /// The `idESPN` field.
    #[serde(rename = "idESPN", default)]
    pub id_espn: Option<String>,
    /// The `idGoogle` field.
    #[serde(rename = "idGoogle", default)]
    pub id_google: Option<String>,
    /// The `strNationality` field.
    #[serde(rename = "strNationality", default)]
    pub nationality: Option<String>,
    /// The `strPlayer` field.
    #[serde(rename = "strPlayer", default)]
    pub player: Option<String>,
    /// The `strPlayerAlternate` field.
    #[serde(rename = "strPlayerAlternate", default)]
    pub player_alternate: Option<String>,
    /// The `strTeam` field.
    #[serde(rename = "strTeam", default)]
    pub team: Option<String>,
    /// The `strTeam2` field.
    #[serde(rename = "strTeam2", default)]
    pub team2: Option<String>,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
    /// The `intSoccerXMLTeamID` field.
    #[serde(
        rename = "intSoccerXMLTeamID",
        default,
        deserialize_with = "util::number"
    )]
    pub soccer_xml_team_id: Option<i64>,
    /// The `dateBorn` field.
    #[serde(rename = "dateBorn", default)]
    pub date_born: Option<String>,
    /// The `dateDied` field.
    #[serde(rename = "dateDied", default)]
    pub date_died: Option<String>,
    /// The `strNumber` field.
    #[serde(rename = "strNumber", default)]
    pub number: Option<String>,
    /// The `dateSigned` field.
    #[serde(rename = "dateSigned", default)]
    pub date_signed: Option<String>,
    /// The `strSigning` field.
    #[serde(rename = "strSigning", default)]
    pub signing: Option<String>,
    /// The `strWage` field.
    #[serde(rename = "strWage", default)]
    pub wage: Option<String>,
    /// The `strOutfitter` field.
    #[serde(rename = "strOutfitter", default)]
    pub outfitter: Option<String>,
    /// The `strKit` field.
    #[serde(rename = "strKit", default)]
    pub kit: Option<String>,
    /// The `strAgent` field.
    #[serde(rename = "strAgent", default)]
    pub agent: Option<String>,
    /// The `strBirthLocation` field.
    #[serde(rename = "strBirthLocation", default)]
    pub birth_location: Option<String>,
    /// The `strDeathLocation` field.
    #[serde(rename = "strDeathLocation", default)]
    pub death_location: Option<String>,
    /// The `strEthnicity` field.
    #[serde(rename = "strEthnicity", default)]
    pub ethnicity: Option<String>,
    /// The `strStatus` field.
    #[serde(rename = "strStatus", default)]
    pub status: Option<String>,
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
    /// The `strGender` field.
    #[serde(rename = "strGender", default)]
    pub gender: Option<String>,
    /// The `strSide` field.
    #[serde(rename = "strSide", default)]
    pub side: Option<String>,
    /// The `strPosition` field.
    #[serde(rename = "strPosition", default)]
    pub position: Option<String>,
    /// The `strCollege` field.
    #[serde(rename = "strCollege", default)]
    pub college: Option<String>,
    /// The `strFacebook` field.
    #[serde(rename = "strFacebook", default)]
    pub facebook: Option<String>,
    /// The `strWebsite` field.
    #[serde(rename = "strWebsite", default)]
    pub website: Option<String>,
    /// The `strTwitter` field.
    #[serde(rename = "strTwitter", default)]
    pub twitter: Option<String>,
    /// The `strInstagram` field.
    #[serde(rename = "strInstagram", default)]
    pub instagram: Option<String>,
    /// The `strYoutube` field.
    #[serde(rename = "strYoutube", default)]
    pub youtube: Option<String>,
    /// The `strHeight` field.
    #[serde(rename = "strHeight", default)]
    pub height: Option<String>,
    /// The `strWeight` field.
    #[serde(rename = "strWeight", default)]
    pub weight: Option<String>,
    /// The `intLoved` field.
    #[serde(rename = "intLoved", default, deserialize_with = "util::number")]
    pub loved: Option<i64>,
    /// The `strThumb` field.
    #[serde(rename = "strThumb", default)]
    pub thumb: Option<String>,
    /// The `strPoster` field.
    #[serde(rename = "strPoster", default)]
    pub poster: Option<String>,
    /// The `strCutout` field.
    #[serde(rename = "strCutout", default)]
    pub cutout: Option<String>,
    /// The `strCartoon` field.
    #[serde(rename = "strCartoon", default)]
    pub cartoon: Option<String>,
    /// The `strRender` field.
    #[serde(rename = "strRender", default)]
    pub render: Option<String>,
    /// The `strBanner` field.
    #[serde(rename = "strBanner", default)]
    pub banner: Option<String>,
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
    /// The `strCreativeCommons` field.
    #[serde(rename = "strCreativeCommons", default)]
    pub creative_commons: Option<String>,
    /// The `strCreativeCommonsAttribution` field.
    #[serde(rename = "strCreativeCommonsAttribution", default)]
    pub creative_commons_attribution: Option<String>,
    /// The `strLocked` field.
    #[serde(rename = "strLocked", default)]
    pub locked: Option<String>,
    /// The `strLastName` field.
    #[serde(rename = "strLastName", default)]
    pub last_name: Option<String>,
}

impl Player {
    /// The birth date, or `None` if absent or not a real date.
    #[must_use]
    pub fn birth_date(&self) -> Option<NaiveDate> {
        util::date(self.date_born.as_deref())
    }
}

/// The shorter player record returned by name search.
///
/// Fields are `None` when the API omits them or sends `null` or `""` for a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerSearchResult {
    /// The `idPlayer` field.
    #[serde(rename = "idPlayer", deserialize_with = "util::required_number")]
    pub id_player: i64,
    /// The `idTeam` field.
    #[serde(rename = "idTeam", default, deserialize_with = "util::number")]
    pub id_team: Option<i64>,
    /// The `strPlayer` field.
    #[serde(rename = "strPlayer", default)]
    pub player: Option<String>,
    /// The `strTeam` field.
    #[serde(rename = "strTeam", default)]
    pub team: Option<String>,
    /// The `strSport` field.
    #[serde(rename = "strSport", default)]
    pub sport: Option<String>,
    /// The `strThumb` field.
    #[serde(rename = "strThumb", default)]
    pub thumb: Option<String>,
    /// The `strCutout` field.
    #[serde(rename = "strCutout", default)]
    pub cutout: Option<String>,
    /// The `strNationality` field.
    #[serde(rename = "strNationality", default)]
    pub nationality: Option<String>,
    /// The `dateBorn` field.
    #[serde(rename = "dateBorn", default)]
    pub date_born: Option<String>,
    /// The `strStatus` field.
    #[serde(rename = "strStatus", default)]
    pub status: Option<String>,
    /// The `strGender` field.
    #[serde(rename = "strGender", default)]
    pub gender: Option<String>,
    /// The `strPosition` field.
    #[serde(rename = "strPosition", default)]
    pub position: Option<String>,
    /// The `relevance` field.
    #[serde(rename = "relevance", default, deserialize_with = "util::number")]
    pub relevance: Option<f64>,
}

#[cfg(feature = "http-client")]
impl Player {
    /// Gets a player by ID.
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
    /// let found = thesportsdbcom::models::Player::get(&client, 34145937).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(client: &Client, id: i64) -> Result<Option<Self>, Error> {
        client
            .first(
                constants::LOOKUP_PLAYER_PATH,
                &[("id", &id.to_string())],
                "players",
            )
            .await
    }
    /// Searches players by name.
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
    /// let found = thesportsdbcom::models::Player::search(&client, "Danny Welbeck").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn search(client: &Client, name: &str) -> Result<Vec<PlayerSearchResult>, Error> {
        client
            .list(constants::SEARCH_PLAYERS_PATH, &[("p", name)], "player")
            .await
    }
}
