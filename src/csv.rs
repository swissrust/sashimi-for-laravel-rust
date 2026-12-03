//! Reads rows from CSV text into your type.
//!
//! Each field is read as the type your struct asks for, so `0041` stays text in a `String`
//! field and is a number in an `i64` field. An empty field is `None` in an `Option`.

use serde::de::value::{Error, MapDeserializer};
use serde::de::{DeserializeOwned, Deserializer, IntoDeserializer, Visitor};
use serde::forward_to_deserialize_any;

/// Splits CSV text into records. Fields may be quoted, and a quoted field may hold commas,
/// line breaks, and doubled quotes.
pub(crate) fn records(text: &str) -> Vec<Vec<String>> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        match character {
            '"' if quoted && characters.peek() == Some(&'"') => {
                field.push('"');
                characters.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => record.push(std::mem::take(&mut field)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
            }
            character => field.push(character),
        }
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }

    // A line without anything on it isn't a row.
    records.retain(|record| record.iter().any(|field| !field.trim().is_empty()));
    records
}

/// Reads rows from CSV text whose first line names the columns.
pub(crate) fn rows<T: DeserializeOwned>(text: &str) -> Result<Vec<T>, String> {
    let mut records = records(text.trim_start_matches('\u{feff}')).into_iter();
    let Some(columns) = records.next() else {
        return Ok(Vec::new());
    };
    let columns: Vec<String> = columns
        .iter()
        .map(|column| column.trim().to_owned())
        .collect();

    records
        .enumerate()
        .map(|(index, record)| {
            // The first line names the columns, so the first row is line 2.
            let line = index + 2;
            if record.len() != columns.len() {
                return Err(format!(
                    "line {line} has {} fields, but there are {} columns",
                    record.len(),
                    columns.len()
                ));
            }
            let fields = columns
                .iter()
                .map(String::as_str)
                .zip(record.into_iter().map(Field));

            T::deserialize(MapDeserializer::new(fields))
                .map_err(|error: Error| format!("line {line}: {error}"))
        })
        .collect()
}

/// One field of a record, which becomes whatever type is asked of it.
struct Field(String);

impl<'de> IntoDeserializer<'de, Error> for Field {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

macro_rules! parsed {
    ($($method:ident => $visit:ident),* $(,)?) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
                let text = self.0.trim();
                match text.parse() {
                    Ok(value) => visitor.$visit(value),
                    Err(_) => Err(serde::de::Error::custom(format!("`{text}` isn't a number"))),
                }
            }
        )*
    };
}

impl<'de> Deserializer<'de> for Field {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_string(self.0)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if self.0.trim().is_empty() {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.0.trim().to_ascii_lowercase().as_str() {
            "true" | "yes" | "1" => visitor.visit_bool(true),
            "false" | "no" | "0" | "" => visitor.visit_bool(false),
            other => Err(serde::de::Error::custom(format!(
                "`{other}` isn't true or false"
            ))),
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_enum(self.0.trim().to_owned().into_deserializer())
    }

    parsed! {
        deserialize_i8 => visit_i8, deserialize_i16 => visit_i16, deserialize_i32 => visit_i32,
        deserialize_i64 => visit_i64, deserialize_u8 => visit_u8, deserialize_u16 => visit_u16,
        deserialize_u32 => visit_u32, deserialize_u64 => visit_u64, deserialize_f32 => visit_f32,
        deserialize_f64 => visit_f64,
    }

    forward_to_deserialize_any! {
        i128 u128 char str string bytes byte_buf unit unit_struct seq tuple tuple_struct map struct
        identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(rename_all = "lowercase")]
    enum Region {
        Europe,
        Americas,
    }

    #[derive(Debug, PartialEq, Deserialize)]
    struct Country {
        code: String,
        name: String,
        dial: String,
        population: u64,
        eu: bool,
        region: Region,
        note: Option<String>,
        area: Option<f64>,
    }

    #[test]
    fn fields_become_what_the_struct_asks_for() {
        let text = "code,name,dial,population,eu,region,note,area\n\
                    CH,Switzerland,0041,8700000,false,europe,,41285.5\n\
                    US,\"United States, the\",001,331000000,no,americas,\"says \"\"hi\"\"\",\n";

        let countries: Vec<Country> = rows(text).unwrap();

        assert_eq!(countries.len(), 2);
        assert_eq!(countries[0].dial, "0041");
        assert_eq!(countries[0].population, 8_700_000);
        assert_eq!(countries[0].note, None);
        assert_eq!(countries[0].area, Some(41285.5));
        assert_eq!(countries[1].name, "United States, the");
        assert_eq!(countries[1].note.as_deref(), Some("says \"hi\""));
        assert_eq!(countries[1].region, Region::Americas);
        assert_eq!(countries[1].area, None);
    }

    #[test]
    fn quoted_fields_hold_line_breaks_and_blank_lines_are_skipped() {
        let found = records("a,b\r\n\"one\ntwo\",2\n\n3,4");

        assert_eq!(
            found,
            [vec!["a", "b"], vec!["one\ntwo", "2"], vec!["3", "4"]]
        );
        assert!(records("").is_empty());
    }

    #[test]
    fn mistakes_name_their_line() {
        let short = rows::<Country>("code,name\nCH\n").unwrap_err();
        let odd = rows::<Country>(
            "code,name,dial,population,eu,region,note,area\nCH,Switzerland,0041,many,false,europe,,\n",
        )
        .unwrap_err();
        let missing = rows::<Country>("code,name\nCH,Switzerland\n").unwrap_err();

        assert!(short.contains("line 2 has 1 fields"), "{short}");
        assert!(
            odd.contains("line 2") && odd.contains("`many` isn't a number"),
            "{odd}"
        );
        assert!(missing.contains("missing field"), "{missing}");
    }
}
