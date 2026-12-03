use laravel::console::{Console, command};

/// List the models whose rows live in code
#[command("sashimi:list")]
pub async fn list(console: &mut Console) -> laravel::Result<u8> {
    let shown = crate::tables::shown();
    if shown.is_empty() {
        console.line("No models are shown. Register them with `sashimi::show::<Model>(\"name\")`.");
        return Ok(0);
    }

    let rows: Vec<[String; 4]> = shown
        .into_iter()
        .map(|(name, model)| {
            [
                name,
                model.model.to_owned(),
                model.count().to_string(),
                model.fields().join(", "),
            ]
        })
        .collect();
    console.table(["Name", "Model", "Rows", "Fields"], rows);

    Ok(0)
}
