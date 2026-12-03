---
name: sashimi
description: Defines and uses models whose rows live in code or in a compiled-in JSON or CSV file instead of a database, in a Laravel for Rust application, with the sashimi-for-laravel-rust package. Use for reference data that doesn't change while the application runs (countries, currencies, languages, plans, categories, statuses, wizard steps), when the user asks for a fixed list, a lookup table, a select box's options, or "a model without a table", when a validation rule must check a value against such a list, before writing a migration and a seeder for rows nobody edits, or when the code mentions `sashimi::Model`, `sashimi::csv`, `sashimi::json`, `sashimi::exists`, or `sashimi::show`.
---

# Sashimi

`sashimi::Model` gives a type with fixed rows what a model has (`all`, `find`, `filter`, a validation rule), answered from memory.

## When to use it

Use it when the rows are the same in every environment and only change with a deploy. Before adding a table, a migration, and a seeder for a fixed list, define a Sashimi model instead.

Don't use it, and use the database with the framework's `#[model]`, when:

- users or admins add or change the rows (Sashimi can't write),
- there are more than some thousands of rows (`filter` looks at every row),
- SQL has to filter, join, or paginate the rows together with tables.

A plain Rust `enum` is enough when the values carry no data and nobody lists them.

## Defining one

```rust
// src/models/country.rs
use sashimi::Model;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Country {
    pub code: String,
    pub name: String,
    pub dial: String, // "0041": a String keeps the leading zeros
    pub eu: bool,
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

```csv
code,name,dial,eu
CH,Switzerland,0041,false
DE,Germany,0049,true
```

- `sashimi::csv(text)` reads CSV whose first line names the columns. `sashimi::json(text)` reads a JSON array of objects. Both need `serde::Deserialize` on the type. A few rows can be a `vec![Plan { id: 1, name: "Solo" }, Plan { id: 2, name: "Team" }]` in `rows` directly, with `&'static str` text fields and `type Key = i64`.
- Always `include_str!`: rows are compiled in. Don't read a file at runtime in `rows`.
- CSV fields become the struct's types: numbers; `bool` from `true`/`yes`/`1` and `false`/`no`/`0`/empty; `Option<T>` is `None` when empty; an enum from its variant's name (add `#[serde(rename_all = "lowercase")]` for lowercase data).
- `Key` needs `Eq + Hash + Clone + Display`: `String`, `&'static str`, `i64`.
- `rows` runs once, on the first question. A model's `rows` may read another model.

## Using one

```rust
Country::all()                              // &'static [Country], in the file's order
Country::find("CH")                         // Option<&'static Country>
Country::find_or_fail(code.as_str())?       // laravel::Result<&'static Country>, a 404 when there is none
Country::has("CH")                          // bool
Country::filter(|country| country.eu)       // Vec<&'static Country>
Country::first(|country| country.eu)        // Option<&'static Country>
Country::count()                            // usize
Country::keys()                             // Vec<String>
```

```rust
// A handler: the key comes from the address.
pub async fn show(Params(code): Params<String>) -> laravel::Result<Json<&'static Country>> {
    Ok(Json(Country::find_or_fail(code.as_str())?))
}

// A relationship is a method. Lookups are in memory, so calling it in a loop is fine.
impl Address {
    pub fn country(&self) -> Option<&'static Country> {
        Country::find(self.country_code.as_str())
    }
}
```

## Validating input

```rust
#[laravel::input]
#[validate(anyone)] // who may submit, as every input type needs: `anyone`, `authenticated`, ..
pub struct StoreAddress {
    #[validate(required, sashimi::exists::<Country>())]
    country: String,
    #[validate(sashimi::exists::<Plan>())] // an i64 key: matched by 2 and by "2"
    plan: Option<i64>,
}
```

A value that isn't a key fails with "The selected country is invalid." (422). Use this instead of listing the allowed values in the rule: the list then has one home.

## Mistakes to avoid

| Mistake | Instead |
| --- | --- |
| Passing a key by value: `Country::find(code)`, `Plan::find(2)` | `find`, `find_or_fail`, and `has` take a reference: `Country::find(code.as_str())`, `Country::find("CH")`, `Plan::find(&2)` |
| Cloning rows to return them, or adding lifetimes | Results are `&'static`. Return `&'static Country` or `Json<&'static Country>` |
| Expecting a missing value to fail `sashimi::exists` | It passes. Add `required` |
| A code with leading zeros (`0041`, a postal code) in a number field | Declare it `String` |
| Two rows with one key, or a line that doesn't fit the struct | The model panics when first read: "Two rows of Country have the key `CH`.", "The rows of Country couldn't be read from CSV: line 14: `many` isn't a number." Fix the data |
| Trying to add or change a row at runtime, or writing a migration for the model | There is no write and no table. Edit the file or the `vec!` and deploy |
| Expecting route-model binding | Use `find_or_fail` in the handler |

## After changing the data

Read every model once in a test, so a mistake in a file fails the tests and not the first request:

```rust
#[test]
fn the_data_is_sound() {
    Country::all();
    Plan::all();
}
```

There is nothing to fake or reset in tests: models need no application, no database, and no provider.

## Seeing what exists

Models work without the provider. `providers.add(sashimi::SashimiServiceProvider);` in `src/app.rs` adds the command, the tools, and this skill. A model is invisible to them until it is shown, which needs `serde::Serialize`:

```rust
sashimi::show::<Country>("countries");
```

- `laravel sashimi:list`: the shown models with their name, type, number of rows, and fields.
- MCP tool `sashimi_models`: the same, as `{ "models": [{ "name", "model", "rows", "fields" }] }`.
- MCP tool `sashimi_rows`: arguments `model` (required, the shown name), `key`, `search` (text in any field, any case). Answers `{ "model", "matching", "rows" }` with at most 200 rows.

Both tools need the ability `sashimi.read`. Read them before writing code that depends on which rows exist. Only `show` a model whose rows are for everyone who can reach the MCP server. There are no configuration variables.
