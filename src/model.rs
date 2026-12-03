//! Rows that live in memory, with the questions a model answers.

use std::any::{Any, TypeId, type_name};
use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;
use std::sync::RwLock;

/// The rows of one model, with where each key is.
struct Table<T: Model> {
    rows: Vec<T>,
    by_key: HashMap<T::Key, usize>,
}

/// Each model's table, made the first time the model is asked something, and kept for as long
/// as the application runs.
static TABLES: RwLock<Option<HashMap<TypeId, &'static (dyn Any + Send + Sync)>>> =
    RwLock::new(None);

/// A model whose rows aren't in a database: they are written in your code, or read from a file
/// that is compiled into the application.
///
/// ```
/// use sashimi::Model;
///
/// #[derive(Debug)]
/// struct Plan {
///     slug: &'static str,
///     name: &'static str,
///     seats: u32,
/// }
///
/// impl Model for Plan {
///     type Key = &'static str;
///
///     fn key(&self) -> Self::Key {
///         self.slug
///     }
///
///     fn rows() -> Vec<Self> {
///         vec![
///             Plan { slug: "solo", name: "Solo", seats: 1 },
///             Plan { slug: "team", name: "Team", seats: 10 },
///         ]
///     }
/// }
///
/// assert_eq!(Plan::find("team").unwrap().seats, 10);
/// assert_eq!(Plan::filter(|plan| plan.seats > 1).len(), 1);
/// assert_eq!(Plan::count(), 2);
/// ```
///
/// [`rows`](Self::rows) runs once. After that, every question is answered from memory, and
/// what is returned lives as long as the application: no cloning, no lifetimes to carry.
pub trait Model: Sized + Send + Sync + 'static {
    /// What tells one row from another, such as a `&'static str`, a `String`, or an `i64`.
    type Key: Eq + Hash + Clone + Display + Send + Sync + 'static;

    /// The row's key. No two rows may have the same.
    fn key(&self) -> Self::Key;

    /// The rows. Called once, the first time the model is asked something.
    fn rows() -> Vec<Self>;

    /// Every row, in the order [`rows`](Self::rows) gave them.
    ///
    /// # Panics
    ///
    /// Panics, like every method of the model, when two rows have the same key: that is a
    /// mistake in the data, which should stop the application rather than hide a row.
    fn all() -> &'static [Self] {
        &table::<Self>().rows
    }

    /// The row with a key.
    fn find<Q>(key: &Q) -> Option<&'static Self>
    where
        Self::Key: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let table = table::<Self>();

        table.by_key.get(key).map(|position| &table.rows[*position])
    }

    /// The row with a key, or a 404 when there is none: for a key that comes from an address.
    ///
    /// # Errors
    ///
    /// Fails with a 404 when no row has the key.
    fn find_or_fail<Q>(key: &Q) -> laravel::Result<&'static Self>
    where
        Self::Key: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        Self::find(key).ok_or_else(|| {
            laravel::Error::new(
                404,
                std::io::Error::other(format!("No {} has that key.", short_name::<Self>())),
            )
        })
    }

    /// Whether a row has the key.
    fn has<Q>(key: &Q) -> bool
    where
        Self::Key: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        Self::find(key).is_some()
    }

    /// The rows a question is true for.
    fn filter(wanted: impl Fn(&Self) -> bool) -> Vec<&'static Self> {
        Self::all().iter().filter(|row| wanted(row)).collect()
    }

    /// The first row a question is true for.
    fn first(wanted: impl Fn(&Self) -> bool) -> Option<&'static Self> {
        Self::all().iter().find(|row| wanted(row))
    }

    /// How many rows there are.
    fn count() -> usize {
        Self::all().len()
    }

    /// Every row's key, in the rows' order.
    fn keys() -> Vec<Self::Key> {
        Self::all().iter().map(Self::key).collect()
    }
}

/// The model's table, made on first use.
fn table<T: Model>() -> &'static Table<T> {
    let known = TABLES
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .as_ref()
        .and_then(|tables| tables.get(&TypeId::of::<T>()).copied());
    if let Some(table) = known.and_then(|table| table.downcast_ref::<Table<T>>()) {
        return table;
    }

    // Made outside the lock: a model's rows may ask another model something.
    let rows = T::rows();
    let mut by_key = HashMap::with_capacity(rows.len());
    for (position, row) in rows.iter().enumerate() {
        let key = row.key();
        if by_key.insert(key.clone(), position).is_some() {
            panic!("Two rows of {} have the key `{key}`.", short_name::<T>());
        }
    }
    let made: &'static Table<T> = Box::leak(Box::new(Table { rows, by_key }));

    let mut tables = TABLES
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let kept = *tables
        .get_or_insert_with(HashMap::new)
        .entry(TypeId::of::<T>())
        .or_insert(made);

    // Two threads may have made the table at once; the first one's is everybody's.
    kept.downcast_ref::<Table<T>>().unwrap_or(made)
}

/// A type's name without its path: `Country` for `app::models::Country`.
pub(crate) fn short_name<T>() -> &'static str {
    let name = type_name::<T>();

    name.rsplit("::").next().unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Plan {
        slug: &'static str,
        seats: u32,
    }

    impl Model for Plan {
        type Key = &'static str;

        fn key(&self) -> Self::Key {
            self.slug
        }

        fn rows() -> Vec<Self> {
            vec![
                Plan {
                    slug: "solo",
                    seats: 1,
                },
                Plan {
                    slug: "team",
                    seats: 10,
                },
                Plan {
                    slug: "company",
                    seats: 100,
                },
            ]
        }
    }

    struct Numbered(i64);

    impl Model for Numbered {
        type Key = i64;

        fn key(&self) -> i64 {
            self.0
        }

        fn rows() -> Vec<Self> {
            // A model may be built from another.
            Plan::all()
                .iter()
                .map(|plan| Numbered(i64::from(plan.seats)))
                .collect()
        }
    }

    struct Doubled;

    impl Model for Doubled {
        type Key = String;

        fn key(&self) -> String {
            "same".to_owned()
        }

        fn rows() -> Vec<Self> {
            vec![Doubled, Doubled]
        }
    }

    #[test]
    fn rows_are_found_filtered_and_counted() {
        assert_eq!(Plan::count(), 3);
        assert_eq!(
            Plan::find("team"),
            Some(&Plan {
                slug: "team",
                seats: 10
            })
        );
        assert_eq!(Plan::find("free"), None);
        assert!(Plan::has("solo"));
        assert_eq!(Plan::keys(), ["solo", "team", "company"]);
        assert_eq!(Plan::filter(|plan| plan.seats >= 10).len(), 2);
        assert_eq!(
            Plan::first(|plan| plan.seats >= 10).map(|plan| plan.slug),
            Some("team")
        );
        assert!(Plan::find_or_fail("team").is_ok());
        assert!(Plan::find_or_fail("free").is_err());
    }

    #[test]
    fn rows_are_made_once_and_stay_where_they_are() {
        let first: *const Plan = Plan::find("solo").unwrap();
        let again: *const Plan = Plan::find("solo").unwrap();

        assert_eq!(first, again);
    }

    #[test]
    fn keys_of_other_types_work_and_models_build_on_models() {
        assert!(Numbered::has(&10));
        assert!(!Numbered::has(&11));
        assert_eq!(Numbered::keys(), [1, 10, 100]);
    }

    #[test]
    #[should_panic(expected = "Two rows of Doubled have the key `same`.")]
    fn two_rows_with_one_key_are_a_mistake() {
        Doubled::all();
    }
}
