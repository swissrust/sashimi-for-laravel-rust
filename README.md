# Sashimi for Laravel Rust

[![Tests](https://github.com/swissrust/sashimi-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/sashimi-for-laravel-rust/actions/workflows/tests.yml)
[![Crates.io](https://img.shields.io/crates/v/sashimi-for-laravel-rust.svg)](https://crates.io/crates/sashimi-for-laravel-rust)
[![License](https://img.shields.io/crates/l/sashimi-for-laravel-rust.svg)](LICENSE.md)

Models without a database for [Laravel for Rust](https://laravel.com/rust) applications. Countries, plans, categories: rows that live in your code or in a JSON or CSV file, typed, indexed, and in memory.

```rust
use sashimi::Model;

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

```rust
Country::find("CH");
Country::filter(|country| country.eu);
Country::all();
```

- [Why](#why)
- [Installation](#installation)
- [Defining a model](#defining-a-model): [rows in code](#rows-in-code), [rows from JSON](#rows-from-json), [rows from CSV](#rows-from-csv)
- [Asking a model](#asking-a-model)
- [In handlers](#in-handlers)
- [Validation](#validation)
- [Relationships](#relationships)
- [Showing models to people and agents](#showing-models-to-people-and-agents)
- [Mistakes in the data](#mistakes-in-the-data)
- [What it doesn't do](#what-it-doesnt-do)

## Why

Some data never changes while the application runs. It doesn't need a table, a migration, a seeder, or a query. It needs to be found by its key, listed in a select box, and checked when a form names it.

The name is a nod to [Sushi](https://github.com/calebporzio/sushi), which gives PHP's Eloquent models rows from an array. Sushi does it by putting the array into a SQLite database behind the scenes, because Eloquent only speaks SQL. Rust doesn't need the detour:

| | Rows in a table | Sashimi |
| --- | --- | --- |
| Finding a row by its key | A query | A lookup in a hash map, in memory |
| What you get | A row to map to a struct | A reference to your struct, valid as long as the application runs |
| A typo in the data | Found when the row is used | Found when the model is first read, with the line |
| Deploying a change | A migration or a seeder, in every environment | The code |
| Cost to a request | A round trip to the database | None |

It is raw: no database underneath, no cache to warm, no rows to keep in sync.

## Installation

```sh
cargo add sashimi-for-laravel-rust
```

That is enough to define and use models. To list models with `laravel sashimi:list` and let agents read them, also register the provider in `src/app.rs`:

```rust
Application::configure().with_providers(|providers| {
    providers.add(sashimi::SashimiServiceProvider);
})
```

## Defining a model

A model is a type with a key and rows.

### Rows in code

```rust
use sashimi::Model;

pub struct Plan {
    pub slug: &'static str,
    pub name: &'static str,
    pub seats: u32,
}

impl Model for Plan {
    type Key = &'static str;

    fn key(&self) -> Self::Key {
        self.slug
    }

    fn rows() -> Vec<Self> {
        vec![
            Plan { slug: "solo", name: "Solo", seats: 1 },
            Plan { slug: "team", name: "Team", seats: 10 },
        ]
    }
}
```

`rows` runs once, the first time the model is asked something. A key is whatever tells rows apart: a `&'static str`, a `String`, an `i64`.

### Rows from JSON

```rust
#[derive(serde::Deserialize)]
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
        sashimi::json(include_str!("../../resources/data/countries.json"))
    }
}
```

`include_str!` compiles the file into the application, so there is no file to deploy and none to go missing.

### Rows from CSV

```csv
code,name,dial,eu
CH,Switzerland,0041,false
DE,Germany,0049,true
```

```rust
fn rows() -> Vec<Self> {
    sashimi::csv(include_str!("../../resources/data/countries.csv"))
}
```

The first line names the columns. Each field is read as the type your struct asks for:

| Field of the struct | Read from |
| --- | --- |
| `String` | The text as it is: `0041` keeps its zeros |
| A number | The text as a number |
| `bool` | `true`, `yes`, `1`, or `false`, `no`, `0`, or nothing |
| `Option<T>` | `None` when the field is empty |
| An enum | The variant's name |

Fields may be quoted, and a quoted field may hold commas, line breaks, and doubled quotes.

## Asking a model

| | |
| --- | --- |
| `Country::all()` | Every row, in order, as `&'static [Country]` |
| `Country::find("CH")` | The row with the key, as `Option<&'static Country>` |
| `Country::find_or_fail("CH")` | The row, or a 404 |
| `Country::has("CH")` | Whether a row has the key |
| `Country::filter(\|country\| country.eu)` | The rows a question is true for |
| `Country::first(\|country\| country.eu)` | The first such row |
| `Country::count()` | How many rows there are |
| `Country::keys()` | Every key |

What comes back is a reference that lives as long as the application: there is nothing to clone and no lifetime to carry around. For anything else, `all()` is a slice, and everything iterators do works on it:

```rust
let names: Vec<&str> = Country::all().iter().map(|country| country.name.as_str()).collect();
```

A model with an `i64` key is asked with a reference: `Plan::find(&2)`.

## In handlers

A key that comes from an address is found, or the visitor gets a 404:

```rust
pub async fn show(Params(code): Params<String>) -> laravel::Result<Json<&'static Country>> {
    Ok(Json(Country::find_or_fail(code.as_str())?))
}
```

A select box gets every row:

```rust
inertia::render("Addresses/Create", props! { "countries" => Country::all() })
```

## Validation

`sashimi::exists` passes when the submitted value is a key:

```rust
#[laravel::input]
pub struct StoreAddress {
    #[validate(required, sashimi::exists::<Country>())]
    country: String,
}
```

A value that isn't a key is refused with *The selected country is invalid.* A missing value passes, so combine the rule with `required`. Keys are compared as text, so a model with a number as its key is matched by `7` and by `"7"`.

## Relationships

A relationship is a method:

```rust
impl Address {
    pub fn country(&self) -> Option<&'static Country> {
        Country::find(self.country_code.as_str())
    }
}

impl Country {
    pub fn plans(&self) -> Vec<&'static Plan> {
        Plan::filter(|plan| plan.countries.contains(&self.code.as_str()))
    }
}
```

Finding the country of each of a thousand addresses is a thousand lookups in memory. There is no N+1 to avoid.

## Showing models to people and agents

A model is invisible until you show it:

```rust
sashimi::show::<Country>("countries");
sashimi::show::<Plan>("plans");
```

Shown models need `serde::Serialize`. They are listed by:

```sh
laravel sashimi:list
```

With the [MCP package](https://crates.io/crates/mcp-for-laravel-rust), agents such as Claude Code can read them:

| Tool | Answers |
| --- | --- |
| `sashimi_models` | The shown models: name, type, fields, number of rows |
| `sashimi_rows` | The rows of one: all, the one with a key, or the ones that contain a text |

So an agent that writes a form knows which plans exist, instead of guessing. Don't show a model whose rows hold something that isn't for everyone who can reach your MCP server.

A caller with a token of its own (`MCP_TOKENS`) needs an ability for these tools: `sashimi.read` for `sashimi_models`, `sashimi_rows`. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal may call them all.

The package ships an [agent skill](https://agentskills.io), which `laravel mcp:install` writes to `.agents/skills`.

## Mistakes in the data

The data is part of your code, so a mistake in it is treated like one: the application panics the first time the model is read, and says what is wrong.

```text
The rows of Country couldn't be read from CSV: line 14: `many` isn't a number.
Two rows of Country have the key `CH`.
```

To find such mistakes when the application starts, and in your tests, rather than on the first request, read every model once:

```rust
#[test]
fn the_data_is_sound() {
    Country::all();
    Plan::all();
}
```

## What it doesn't do

- **It doesn't write.** Rows can't be added or changed while the application runs. Data that changes belongs in the database.
- **It doesn't query with SQL**, and its rows can't be joined with tables in a query. Join in Rust, as [Relationships](#relationships) shows.
- **It doesn't read files at runtime.** Rows come from the code and from files compiled into it. A change is a deploy.
- **It doesn't suit millions of rows.** `filter` looks at every row, and everything is in memory. Thousands are fine; for more, use the database or a search engine.
- **It doesn't bind route parameters by itself.** Use `find_or_fail` in the handler.

## License

MIT. See [LICENSE.md](LICENSE.md).
