//! Models without a database for Laravel for Rust applications.
//!
//! Some data never changes while the application runs: countries, plans, categories, the
//! steps of a wizard. It doesn't need a table, a migration, or a query. [`Model`] gives such
//! rows what a model has: `all`, `find`, `filter`, and a validation rule, from memory.
//!
//! - [`Model`] is the trait your type implements: a key, and its rows.
//! - [`json`] and [`csv`] read the rows from a file that is compiled into the application.
//! - [`exists`] validates that a submitted value is a key.
//! - [`show`] lets a command and agents see a model.
//!
//! See the [README](https://github.com/swissrust/sashimi-for-laravel-rust) for the guide.

mod commands;
mod csv;
mod model;
mod provider;
mod rule;
mod source;
mod tables;
mod tools;

pub use model::Model;
pub use provider::SashimiServiceProvider;
pub use rule::{Exists, exists};
pub use source::{csv, json};
pub use tables::show;
