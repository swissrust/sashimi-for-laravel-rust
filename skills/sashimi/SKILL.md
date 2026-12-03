---
name: sashimi
description: Defines and uses models whose rows live in code or in a compiled-in JSON or CSV file instead of a database, in a Laravel for Rust application, with the sashimi-for-laravel-rust package. Use for reference data that doesn't change while the application runs (countries, currencies, plans, categories, statuses, steps), when a select box or a validation rule needs a fixed list, or when the code mentions `sashimi::Model`, `sashimi::csv`, `sashimi::json`, or `sashimi::exists`.
---

# Sashimi

`sashimi::Model` gives a type with fixed rows what a model has, from memory.

## When to use it

Use it when the rows are the same in every environment and only change with a deploy. Use the database when users or admins change the rows, when there are more than some thousands, or when SQL has to filter or join them.

Before adding a table, a migration, and a seeder for a fixed list, define a model instead.

## Defining one

```rust
use sashimi::Model;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Country {
    pub code: String,
    pub name: String,
}

impl Model for Country {
    type Key = String;

    fn key(&self) -> String {
        self.code.clone()
    }

    fn rows() -> Vec<Self> {
        sashimi::csv(include_str!("../../resources/data/countries.csv"))
    }
}
```

- Put the type where the application's models are, and the file under `resources/data`.
- `sashimi::json` reads a JSON array, `sashimi::csv` a CSV whose first line names the columns. A few rows can be written as a `vec![..]` in `rows` directly.
- In CSV, a field becomes the type the struct asks for. Declare codes with leading zeros as `String`.
- Keys must be unique. Two rows with one key panic when the model is first read.

## Using one

```rust
Country::find("CH")                       // Option<&'static Country>
Country::find_or_fail(code.as_str())?     // 404 when there is none
Country::filter(|country| country.eu)     // Vec<&'static Country>
Country::all()                            // &'static [Country]
```

- What comes back is `&'static`: don't clone rows to return them.
- A number key is asked by reference: `Plan::find(&2)`.
- A relationship is a method that calls `find` or `filter`. Lookups are in memory, so calling one in a loop is fine.

## Validating input

```rust
#[validate(required, sashimi::exists::<Country>())]
country: String,
```

Use this instead of listing the allowed values in the rule: the list then has one home.

## After changing the data

Read every model once in a test, so that a mistake in a file fails the tests and not the first request:

```rust
#[test]
fn the_data_is_sound() {
    Country::all();
}
```

## Seeing what exists

`laravel sashimi:list`, or the tools `sashimi_models` and `sashimi_rows`, list the models that were registered with `sashimi::show::<Country>("countries")`. Read them before writing code that depends on which rows exist. Only register a model with `show` when its rows are for everyone who can reach the MCP server.
