//! Round-trips captured API responses through the models without losing fields.

use std::collections::BTreeSet;

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use thesportsdbcom::models::*;

fn round_trip<T>(json: &str, envelope: &str)
where
    T: DeserializeOwned + Serialize + PartialEq + std::fmt::Debug,
{
    let response: Value = serde_json::from_str(json).expect("fixture is JSON");
    let records = response[envelope].as_array().expect("envelope is an array");
    assert!(!records.is_empty());

    for record in records {
        let model: T = serde_json::from_value(record.clone()).expect("record decodes");
        let encoded = serde_json::to_value(&model).expect("model encodes");
        let keys = |v: &Value| -> BTreeSet<String> {
            v.as_object().expect("object").keys().cloned().collect()
        };
        let lost: Vec<_> = keys(record).difference(&keys(&encoded)).cloned().collect();
        assert!(lost.is_empty(), "fields lost: {lost:?}");

        for (key, value) in record.as_object().expect("object") {
            let blank = value.is_null() || value.as_str() == Some("");
            assert!(blank || !encoded[key].is_null(), "{key} lost its value");
        }

        let again: T = serde_json::from_value(encoded).expect("re-decodes");
        assert_eq!(model, again);
    }
}

macro_rules! fixtures {
    ($($name:ident: $model:ty, $file:literal, $envelope:literal;)*) => {$(
        #[test]
        fn $name() {
            round_trip::<$model>(include_str!(concat!("fixtures/", $file, ".json")), $envelope);
        }
    )*};
}

fixtures! {
    sports: Sport, "sports", "sports";
    league_list: League, "leagues", "leagues";
    league: League, "league", "leagues";
    seasons: Season, "seasons", "seasons";
    table: Standing, "table", "table";
    team: Team, "team", "teams";
    team_search: Team, "searchteams", "teams";
    player: Player, "player", "players";
    player_search: PlayerSearchResult, "searchplayers", "player";
    venue: Venue, "venue", "venues";
    venue_search: Venue, "searchvenues", "venues";
    season_events: Event, "season_events", "events";
    next_events: Event, "next", "events";
    previous_events: Event, "past", "events";
    event: Event, "result", "events";
    event_search: Event, "searchevents", "event";
    event_results: EventResult, "eventresults", "results";
    // Livescore is premium-only, so this fixture is the example from the vendor's OpenAPI spec.
    livescore: LiveScore, "livescore", "livescore";
}
