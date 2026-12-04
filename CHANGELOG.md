# Changelog

## 0.3.0

- Needs Laravel for Rust 0.2 and MCP for Laravel Rust 2. An application on Laravel for Rust 0.1 stays on version 0.2 of this package. Nothing else changes: no code or configuration of an application needs to be touched for this package.

## 0.2.0

- The tools for agents need an ability from callers with a token of their own: `sashimi.read` for `sashimi_models`, `sashimi_rows`. Nothing changes for `MCP_TOKEN` and for `mcp:serve`.
- Needs MCP for Laravel Rust 1.2.

## 0.1.0

- `Model`: a key and rows, with `all`, `find`, `find_or_fail`, `has`, `filter`, `first`, `count`, and `keys`, answered from memory with references that live as long as the application.
- `sashimi::json` and `sashimi::csv` read rows from a file that is compiled into the application. CSV fields are read as the type the struct asks for.
- `sashimi::exists::<Model>()`, a validation rule that passes when the submitted value is a key.
- Two rows with one key, and rows that don't fit their type, stop the application with a message that names the model and the line.
- `sashimi::show` lets `sashimi:list` and the tools `sashimi_models` and `sashimi_rows` see a model, and an agent skill.
