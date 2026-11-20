The stages that `verify` runs over this repository, and what they share: starting a tool, and telling a tool's findings from its failure.
A folder of `xtask`: the stages that run the toolchain's own tools, cargo-deny and `reuse`, and the folders of the stages `guides` and `source` and of the Python member's stages.

## Rules

- **The workspace's lints are set once, in `[workspace.lints]` of the root `Cargo.toml`, and each is denied,** so that `cargo clippy` alone gives `verify`'s verdict. Every crate inherits them: `cargo::missing_lints_inheritance` refuses a manifest with no `[lints]`.

## Map

<!-- begin generated map -->
- [`guides/`](guides/AGENTS.md): the lints on the hubs, the `AGENTS.md` files that an agent reads from the root down to where it works: the stage `guides` of `verify`.
- [`python/`](python/AGENTS.md): the Python member, `python/`: the five stages that judge it, and what they share.
- [`source/`](source/AGENTS.md): holds the lints that read the syntax of the tree's own source: every test has an oracle, and every test states its scenario.
<!-- end generated map -->
