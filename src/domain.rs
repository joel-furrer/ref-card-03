use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use thiserror::Error;

#[derive(Serialize)]
pub(crate) struct Section {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Joke {
    pub id: i64,
    pub text: String,
    pub rating: i32,
    pub creation_date: NaiveDate,
    pub section: Section,
}

#[derive(Debug, Error)]
pub(crate) enum InvalidJoke {
    #[error("Enter joke text.")]
    BlankText,
    #[error("Joke text must be at most 65535 bytes and contain no null characters.")]
    InvalidText,
    #[error("Choose a rating between 0 and 10.")]
    Rating,
    #[error("Enter a valid date in YYYY-MM-DD format.")]
    Date,
    #[error("Select an existing section.")]
    Section,
}

pub(crate) struct JokeDetails {
    pub text: String,
    pub rating: i32,
    pub date: NaiveDate,
}

impl JokeDetails {
    pub fn new(text: String, rating: i32, date: &str) -> Result<Self, InvalidJoke> {
        if text.trim().is_empty() {
            return Err(InvalidJoke::BlankText);
        }
        if text.len() > 65535 || text.contains('\0') {
            return Err(InvalidJoke::InvalidText);
        }
        if !(0..=10).contains(&rating) {
            return Err(InvalidJoke::Rating);
        }
        let parsed = date.parse::<NaiveDate>().map_err(|_| InvalidJoke::Date)?;
        if !(1..=9999).contains(&parsed.year()) || parsed.to_string() != date {
            return Err(InvalidJoke::Date);
        }
        Ok(Self {
            text,
            rating,
            date: parsed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_boundaries_and_whitespace() {
        for text in ["", "  \r\n", "\u{2003}", "abc\0def"] {
            assert!(JokeDetails::new(text.into(), 5, "2024-02-29").is_err());
        }
        assert!(JokeDetails::new("a".repeat(65535), 0, "2024-02-29").is_ok());
        assert!(JokeDetails::new("ü".repeat(32768), 10, "2024-02-29").is_err());
    }

    #[test]
    fn dates_and_ratings() {
        for date in [
            "2023-02-29",
            "2024-2-1",
            "0000-01-01",
            "2020-01-01T00:00:00Z",
        ] {
            assert!(matches!(
                JokeDetails::new("x".into(), 5, date),
                Err(InvalidJoke::Date)
            ));
        }
        for rating in [-1, 11] {
            assert!(matches!(
                JokeDetails::new("x".into(), rating, "2024-02-29"),
                Err(InvalidJoke::Rating)
            ));
        }
        for rating in [0, 10] {
            assert!(JokeDetails::new("x".into(), rating, "2024-02-29").is_ok());
        }
    }
}
