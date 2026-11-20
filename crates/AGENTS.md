The Rust workspace: every crate of the product, in the folder of its row.
Three rows hold a crate so far: `hosts`, `faces` and `formats`.

## Rules

- **A crate's folder is its row, and its last folder is its word,** so that a path says where a crate stands: its package is `importa-<word>`, the program's is `importa`, and `members` of the root `Cargo.toml` names it once, by its folder. Held by MAP-002.
- **Dependencies run downward only: `hosts`, then `faces`, then `formats`.** A host may depend on every row below it, a face on `formats`, and `formats` on nothing of the workspace; nothing depends on a host. So that the published language stays free of what prints it. Cargo refuses a cycle; the direction is held by MAP-001 and MAP-005.
- **A crate's root is its `//!` text, its `mod` lines and what it publishes; inside it the concept is the folder and the role is the file,** so that a path says what a file is for. No `utils`, `helpers`, `common` or `models` gathers one role across concepts.
- **A concept's unit tests sit in its folder, in `tests.rs`, or in `tests/` once that file would pass 500 lines; a crate has one integration binary, `tests/it/`,** because each binary costs a link.
- **A test is a free function whose `///` gives one line, a `Scenario:` and an `Expected behavior:` list, and it names the exact value it expects,** which comes from `docs/spec/`, never from a run. `TEST-005` holds the three parts of the doc and `TEST-017` that the test asserts, both in the stage `source` (`tools/xtask/tests/verify/source/`).
- **[`map.toml`](map.toml) states what each row, context and layer may depend on,** so that a crate's place comes first: the domain's one order, a face on an application alone, only a host on `infrastructure`, a suite in tests alone, a supplier through one crate. Held by MAP-001 to MAP-007, MAP-012.
- **A new row needs a new direction of dependency, and a new crate a boundary that a `mod` cannot hold, or a second program.** Otherwise the new thing is a `mod`.

## Map

<!-- begin generated map -->
- [`hosts/`](hosts/AGENTS.md): programs. They compose, and hold no logic.
- [`faces/`](faces/AGENTS.md): what a caller meets. A face adapts, and never decides.
- [`formats/`](formats/AGENTS.md): the published language: the one output of a command, its refusals, the registry of codes and reasons, and the tree's description, with their schemas.
<!-- end generated map -->

## Language

Owns:

- **row**: a folder of `crates/` whose crates depend only on the rows below it.
- **host**: a program somebody runs. It composes, and neither decides nor translates.
- **face**: what a caller meets: it turns a caller's words into a call, and returns the answer in the published language.
- **crate**: one of our own Cargo packages, named by its folder.

Never says: module, package, import or file, for our own Rust. Under `crates/` those four words are Python's, the subject; ours are a `mod`, a crate, "depends on", and a path.

## Commands

```sh
cargo metadata --format-version 1 --no-deps  # the workspace's members
cargo nextest run -p importa-cli  # one crate's tests
cargo run -q -p importa -- describe  # the program, on its own tree
```

## Pointers

- [`docs/spec/output.md`](../docs/spec/output.md), what every command prints
