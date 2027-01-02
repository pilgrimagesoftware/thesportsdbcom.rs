//! Deserialization helpers for TheSportsDB's quirks.

use std::{fmt::Display, str::FromStr};

use chrono::NaiveDate;
use serde::{de, Deserialize, Deserializer};

#[derive(Deserialize)]
#[serde(untagged)]
enum Raw<T> {
    Number(T),
    Text(String),
}

/// Reads a number sent as a string or a number. `null` and blank become `None`;
/// any other text is an error.
pub(crate) fn number<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + FromStr,
    T::Err: Display,
{
    match Option::<Raw<T>>::deserialize(deserializer)? {
        None => Ok(None),
        Some(Raw::Number(n)) => Ok(Some(n)),
        Some(Raw::Text(s)) if s.trim().is_empty() => Ok(None),
        Some(Raw::Text(s)) => s.trim().parse().map(Some).map_err(de::Error::custom),
    }
}

/// Like [`number`], for fields every record must carry.
pub(crate) fn required_number<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + FromStr,
    T::Err: Display,
{
    number(deserializer)?.ok_or_else(|| de::Error::custom("missing required number"))
}

/// Parses `YYYY-MM-DD`; placeholders such as `0000-00-00` become `None`.
pub(crate) fn date(text: Option<&str>) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text?, "%Y-%m-%d").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize)]
    struct Row {
        #[serde(default, deserialize_with = "number")]
        n: Option<i64>,
    }

    #[test]
    fn number_accepts_strings_numbers_and_blanks() {
        let cases = [
            (r#"{"n":"42"}"#, Some(42)),
            (r#"{"n":42}"#, Some(42)),
            (r#"{"n":" -1 "}"#, Some(-1)),
            (r#"{"n":""}"#, None),
            (r#"{"n":null}"#, None),
            ("{}", None),
        ];
        for (json, expected) in cases {
            let row: Row = serde_json::from_str(json).expect(json);
            assert_eq!(row.n, expected, "{json}");
        }
    }

    #[test]
    fn number_rejects_other_text() {
        assert!(serde_json::from_str::<Row>(r#"{"n":"1,000"}"#).is_err());
    }

    #[test]
    fn date_ignores_placeholders() {
        assert!(date(Some("2024-05-19")).is_some());
        assert_eq!(date(Some("0000-00-00")), None);
        assert_eq!(date(None), None);
    }
}
