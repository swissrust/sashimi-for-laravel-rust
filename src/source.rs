//! Rows from a JSON or CSV file that is compiled into the application.

use serde::de::DeserializeOwned;

use crate::model::short_name;

/// Reads rows from a JSON array. Use it in [`Model::rows`](crate::Model::rows) with a file that
/// is compiled into the application:
///
/// ```
/// # #[derive(serde::Deserialize)] struct Country { code: String }
/// let countries: Vec<Country> = sashimi::json(r#"[{ "code": "CH" }, { "code": "DE" }]"#);
/// # assert_eq!(countries[1].code, "DE");
/// // sashimi::json(include_str!("../../resources/data/countries.json"))
/// ```
///
/// # Panics
///
/// Panics when the text isn't a JSON array of rows that fit the type: the file is part of the
/// application, so a mistake in it is a mistake in the code.
pub fn json<T: DeserializeOwned>(text: &str) -> Vec<T> {
    match serde_json::from_str(text) {
        Ok(rows) => rows,
        Err(error) => panic!(
            "The rows of {} couldn't be read from JSON: {error}.",
            short_name::<T>()
        ),
    }
}

/// Reads rows from CSV text whose first line names the columns. Each field is read as the type
/// your struct asks for: `0041` stays text in a `String`, an empty field is `None` in an
/// `Option`, and `true`, `yes`, and `1` are `true` in a `bool`.
///
/// ```
/// # #[derive(serde::Deserialize)] struct Country { code: String, population: u64 }
/// let countries: Vec<Country> = sashimi::csv("code,population\nCH,8700000\nDE,83200000\n");
/// # assert_eq!(countries[0].population, 8_700_000);
/// // sashimi::csv(include_str!("../../resources/data/countries.csv"))
/// ```
///
/// # Panics
///
/// Panics when a line doesn't fit the type, and says which.
pub fn csv<T: DeserializeOwned>(text: &str) -> Vec<T> {
    match crate::csv::rows(text) {
        Ok(rows) => rows,
        Err(error) => panic!(
            "The rows of {} couldn't be read from CSV: {error}.",
            short_name::<T>()
        ),
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct Country {
        code: String,
    }

    #[test]
    fn rows_are_read_from_json_and_csv() {
        let from_json: Vec<Country> = super::json(r#"[{ "code": "CH" }]"#);
        let from_csv: Vec<Country> = super::csv("code\nCH\nDE\n");

        assert_eq!(from_json[0].code, "CH");
        assert_eq!(from_csv.len(), 2);
    }

    #[test]
    #[should_panic(expected = "The rows of Country couldn't be read from JSON")]
    fn json_that_does_not_fit_is_a_mistake() {
        super::json::<Country>(r#"[{ "name": "Switzerland" }]"#);
    }

    #[test]
    #[should_panic(expected = "The rows of Country couldn't be read from CSV: line 2")]
    fn csv_that_does_not_fit_is_a_mistake() {
        super::csv::<Country>("code,name\nCH\n");
    }
}
