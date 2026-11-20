The repository's own tool: `xtask` judges a change, writes the generated files and checks the pinned tools.
Members outside the rows: a tool is no part of the product, and each stands in `tools/<name>`.

## Rules

- **A member outside `crates/` states `publish = false`, and depends on a crate of the workspace only where `crates/map.toml` lists it,** so that a tool is never published; `xtask` is given none, so that no change to the product rebuilds the tool that judges it. Held by MAP-002.

## Map

<!-- begin generated map -->
- [`xtask/`](xtask/AGENTS.md): judges a change to the repository with `cargo xtask verify`, writes every generated file with `cargo xtask gen`, and checks the pinned tools with `cargo xtask doctor`.
<!-- end generated map -->
