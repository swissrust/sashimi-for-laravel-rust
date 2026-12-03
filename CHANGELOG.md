# Changelog

## 0.1.0

- `Model`: a key and rows, with `all`, `find`, `find_or_fail`, `has`, `filter`, `first`, `count`, and `keys`, answered from memory with references that live as long as the application.
- `sashimi::json` and `sashimi::csv` read rows from a file that is compiled into the application. CSV fields are read as the type the struct asks for.
- `sashimi::exists::<Model>()`, a validation rule that passes when the submitted value is a key.
- Two rows with one key, and rows that don't fit their type, stop the application with a message that names the model and the line.
- `sashimi::show` lets `sashimi:list` and the tools `sashimi_models` and `sashimi_rows` see a model, and an agent skill.
