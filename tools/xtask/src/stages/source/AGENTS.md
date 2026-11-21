Holds the lints that read the syntax of the tree's own source: a test's oracle and its scenario, the word `unsafe`, and a suppression's form.
A folder of `xtask`: the stage `source`, which reads through `../../syntax/`.

## Rules

- **Every test holds an oracle,** so that no test passes whatever the code does (`TEST-017`). `oracle.rs` says what counts in Rust and in Python, and what a reader of syntax does not see. Held by `../../../tests/verify/source/samples.rs`.
- **Every test's doc holds three parts, in this order: a first line, a paragraph that opens with `Scenario:`, and `Expected behavior:` with at least one `- ` item,** so that a reader knows what a test sets up and what must come of it (`TEST-005`). The doc is read as Markdown by a parser, never by hand: `scenario.rs` states the blocks. The lint judges the form; whether each outcome is asserted is a review's. Held by the tests of `scenario.rs` and by `../../../tests/verify/source/samples.rs`.
- **`unsafe` appears nowhere, and no attribute lowers its refusal** (`UNSAFE-001`). No crate has an exception: one arrives with the crate that needs it, where `../../../../../crates/map.toml` states a crate's. Held by `../../../tests/verify/source/forms.rs`.
- **A suppression names its lint and its reason, in place, in one form** (`LINTS-002`): `suppression.rs` says which forms are Clippy's and Ruff's to refuse, and which its own. Held by the same file.
- **Which functions are tests is said once, in `../../syntax/test.rs`,** so that these lints and `TEST-016` judge the same functions; a test that a macro makes is seen by none of them, and review holds it.
- **No finding of this folder is listed in `known.toml`,** since each is mended in the change that brings it. Held by the roster of `../../known/list.rs`, which names none.
- **The stage reads every Rust file of each crate that the change affects, each once, and the Python member's files when the change touches it, in one run of the reader,** so that it starts ast-grep once; `walk.rs` says which folder is cargo's own, and a folder too deep to read is the finding `[source]`. Held by `../../../tests/verify/source/stage.rs` and `../../../tests/verify/source/walk.rs`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^source::/) | test(/stages::source/)'  # this folder's tests and its recorded samples
```
