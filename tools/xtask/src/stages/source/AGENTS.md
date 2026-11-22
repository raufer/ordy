Holds the lints that read the syntax of the tree's own source: a test's oracle and its scenario, the word `unsafe`, and a suppression's form.
A folder of `xtask`: the stage `source`, which reads through `../../syntax/`.

## Rules

- **Every test holds an oracle** (`TEST-017`), so that no test passes whatever the code does. `oracle.rs` says what counts. Held by `../../../tests/verify/source/samples.rs`.
- **Every test's doc holds three parts, in this order: a first line, a paragraph that opens with `Scenario:`, and `Expected behavior:` with at least one `- ` item** (`TEST-005`). A parser reads the doc as Markdown: `scenario.rs` states the blocks. Held by its tests and the same samples.
- **`unsafe` appears nowhere, a doc test among them, and no attribute lowers its refusal** (`UNSAFE-001`). No crate has an exception: one arrives with the crate that needs it, where `../../../../../crates/map.toml` states a crate's. Held by `../../../tests/verify/source/forms.rs`.
- **A suppression names its lint and its reason, in place, in one form** (`LINTS-002`): `suppression.rs` states the form in Rust and in Python. Held by the same file.
- **A crate's root is navigation** (`STRUCT-005`), as `root.rs` states. Held by `../../../tests/verify/source/roots.rs`.
- **Which functions are tests is said once, in `../../syntax/test.rs`,** so that these lints and `TEST-016` judge the same functions.
- **No finding of this folder is listed in `known.toml`.** Held by the roster of `../../known/list.rs`.
- **The stage reads every Rust file of each crate that the change affects, and the Python member's files that git holds when the change touches it;** nothing under `../../../../../upstream/` or `../../../../../docs/`, and no folder of `../../../../` that is no member. Code that enters a crate from a file it does not read, a target's source among them, or a doc test from any file; a `use` that renames `test` or a macro that a reader follows; a read that no form follows (`followed.rs`); and a folder too deep, are its own finding, `[source]` (`entry.rs`, `walk.rs`). Held by `stage.rs` and `walk.rs` of `../../../tests/verify/source/`, and `../../../tests/verify/selection/reads/refused.rs`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^source::/) | test(/stages::source/)'  # this folder's tests and its recorded samples
```
