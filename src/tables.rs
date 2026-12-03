//! The models that are shown to people and agents: by a command, and through MCP.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use serde::Serialize;
use serde_json::Value;

use crate::model::{Model, short_name};

/// A model that was registered to be shown.
#[derive(Clone)]
pub(crate) struct Shown {
    pub(crate) model: &'static str,
    count: Arc<dyn Fn() -> usize + Send + Sync>,
    rows: Arc<dyn Fn() -> Vec<(String, Value)> + Send + Sync>,
}

static SHOWN: RwLock<BTreeMap<String, Shown>> = RwLock::new(BTreeMap::new());

/// Shows a model under a name: `sashimi:list` lists it, and agents can read its rows through
/// the application's MCP server. Models you don't register stay invisible to both.
///
/// ```
/// # use sashimi::Model;
/// # #[derive(serde::Serialize)] struct Plan { slug: &'static str }
/// # impl Model for Plan {
/// #     type Key = &'static str;
/// #     fn key(&self) -> Self::Key { self.slug }
/// #     fn rows() -> Vec<Self> { vec![Plan { slug: "solo" }] }
/// # }
/// sashimi::show::<Plan>("plans");
/// ```
///
/// The rows aren't read until somebody asks for them.
pub fn show<T: Model + Serialize>(name: &str) {
    let shown = Shown {
        model: short_name::<T>(),
        count: Arc::new(T::count),
        rows: Arc::new(|| {
            T::all()
                .iter()
                .map(|row| {
                    (
                        row.key().to_string(),
                        serde_json::to_value(row).unwrap_or(Value::Null),
                    )
                })
                .collect()
        }),
    };

    SHOWN
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(name.to_owned(), shown);
}

/// The registered models by name, in alphabetical order.
pub(crate) fn shown() -> Vec<(String, Shown)> {
    SHOWN
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .iter()
        .map(|(name, shown)| (name.clone(), shown.clone()))
        .collect()
}

impl Shown {
    pub(crate) fn count(&self) -> usize {
        (self.count)()
    }

    /// Each row with its key, as JSON.
    pub(crate) fn rows(&self) -> Vec<(String, Value)> {
        (self.rows)()
    }

    /// The names of a row's fields, read from the first row.
    pub(crate) fn fields(&self) -> Vec<String> {
        self.rows()
            .first()
            .and_then(|(_, row)| {
                row.as_object()
                    .map(|fields| fields.keys().cloned().collect())
            })
            .unwrap_or_default()
    }
}
