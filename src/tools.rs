//! What AI agents can read of the models that were registered with `sashimi::show`.

use mcp::Tool;
use serde_json::{Value, json};

/// How many rows one call answers with at most.
const MOST_ROWS: usize = 200;

pub(crate) fn register() {
    mcp::register(
        Tool::new(
            "sashimi_models",
            "The application's models whose rows live in code instead of a database (reference data such as \
             countries, plans, or categories): each one's name, type, fields, and number of rows. Use it to learn \
             which values exist before writing code that depends on them.",
        )
        .closed_world()
        .idempotent()
        .requires("sashimi.read")
        .handle(|_| async {
            let models: Vec<Value> = crate::tables::shown()
                .into_iter()
                .map(|(name, shown)| {
                    json!({ "name": name, "model": shown.model, "rows": shown.count(), "fields": shown.fields() })
                })
                .collect();

            Ok(json!({ "models": models }))
        }),
    );

    mcp::register(
        Tool::new(
            "sashimi_rows",
            "The rows of one of the models `sashimi_models` lists: all of them (up to 200), the one with a key, or \
             the ones that contain a text.",
        )
        .text("model", "The model's name, as `sashimi_models` lists it.")
        .optional_text("key", "Only the row with this key.")
        .optional_text("search", "Only rows that contain this text in any field, whatever the case.")
        .closed_world()
        .idempotent()
        .requires("sashimi.read")
        .handle(|arguments| async move {
            let name = arguments["model"].as_str().unwrap_or_default();
            let shown = crate::tables::shown();
            let Some((_, model)) = shown.iter().find(|(known, _)| known == name) else {
                let names: Vec<&str> = shown.iter().map(|(name, _)| name.as_str()).collect();
                return Err(format!("No model is shown as `{name}`. There are: {}.", names.join(", ")));
            };
            let search = arguments["search"].as_str().map(str::to_lowercase);

            let all = model.rows();
            let matching: Vec<&Value> = all
                .iter()
                .filter(|(key, _)| arguments["key"].as_str().is_none_or(|wanted| key == wanted))
                .filter(|(_, row)| {
                    search
                        .as_deref()
                        .is_none_or(|search| row.to_string().to_lowercase().contains(search))
                })
                .map(|(_, row)| row)
                .collect();

            Ok(json!({
                "model": name,
                "matching": matching.len(),
                "rows": matching.iter().take(MOST_ROWS).collect::<Vec<_>>(),
            }))
        }),
    );
}
