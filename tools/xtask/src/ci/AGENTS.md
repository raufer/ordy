What the workflow `.github/workflows/ci.yml` asks of the tool: the table that CI installs the pinned tools from, held to the pins.

## Rules

- **A tool that CI must install is a row of `[package.metadata.archives]` in `../../Cargo.toml`, beside its pin, and no edit of the workflow,** so that the workflow names no tool. Held by `../../tests/verify/ci/archives.rs`.
- **A row states the release's `version`, the archive's `address` with that version in it, its `sha256`, its `kind` and the `programs` to take out of it,** so that the workflow's one loop installs it; the version is the tool's pin, the checksum is the one that the release's own digest gives, and the kind is `tar.gz` or `zip`. Held by `archives::judge` (`PIN-001`) and its tests.
- **`Pinned::source` in `../doctor.rs` says how CI comes by each pinned tool,** so that a tool added to `Pinned` is given a row, or the reason it has none.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/ci::/)'  # the table and the workflow, held
```
