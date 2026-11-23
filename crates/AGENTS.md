The Rust workspace: every crate of the product, in the folder of its row.

## Rules

- **A crate's folder is its row, and its last folder is its word,** so that a path says where a crate stands: its package is `ordy-<word>`, the program's is `ordy`, and `members` of the root `Cargo.toml` names it once, by its folder. Held by MAP-002.
- **Dependencies run downward only: `hosts`, then `faces`, then `formats`,** which depends on nothing of the workspace, so that the published language stays free of what prints it. Cargo refuses a cycle. Held by MAP-001 and MAP-005.
- **A crate is laid out as [`inside-a-crate.md`](../.agents/skills/architecture/references/inside-a-crate.md) says:** its root, its folders and the names of its files.
- **A test sits where [`kinds-and-places.md`](../.agents/skills/writing-tests/references/kinds-and-places.md) says its kind does.**
- **A test has the form that [`form.md`](../.agents/skills/writing-tests/references/form.md) states.** The reference says what holds each part.
- **[`map.toml`](map.toml) states what each row, context and layer may depend on,** so that a crate's place comes first: [`the-map.md`](../.agents/skills/architecture/references/the-map.md) says the rest. Held by MAP-001 to MAP-007, MAP-012.
- **A new row needs a new direction of dependency, and a new crate a boundary that a `mod` cannot hold, or a second program.** Otherwise the new thing is a `mod`.

## Map

<!-- begin generated map -->
- [`hosts/`](hosts/AGENTS.md): the programs: each composes, and holds no logic.
- [`faces/`](faces/AGENTS.md): what a caller meets: a face adapts, and never decides.
- [`contexts/`](contexts/AGENTS.md): the two bounded contexts, the engine and the session.
- [`formats/`](formats/AGENTS.md): the published language: the one output of a command, its refusals, the registry of codes and reasons, the tree's description, a profile and a run's record, with their schemas.
- [`mechanisms/`](mechanisms/AGENTS.md): closed formal machinery that knows no word of ordy.
- [`utils/`](utils/AGENTS.md): plumbing with no policy that two crates use.
<!-- end generated map -->

## Language

Owns:

- **row**: a folder of `crates/` whose crates depend only on the rows below it.
- **host**: what is run or loaded. It composes, and neither decides nor translates.
- **face**: what a caller meets: it turns a caller's words into a call, and returns the answer in the published language.
- **crate**: one of our own Cargo packages, named by its folder.
- **context**: a folder of `contexts/`: the engine, or the session.
- **layer**: a folder of a context, `application` down to `domain`.
- **supplier**: a third party whose crate carries a foreign language.
- **wrapper**: a crate that a supplier's crate enters through.
- **suite**: `<port>-suite`, what every adapter of a port must do.

Never says: module, package, import or file, for our own Rust: those are Python's, the subject, and ours are a `mod`, a crate, "depends on" and a path.

## Commands

```sh
cargo metadata --format-version 1 --no-deps  # the workspace's members
cargo nextest run -p ordy-cli  # one crate's tests
```
