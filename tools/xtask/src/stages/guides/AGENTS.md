The lints on the hubs, the `AGENTS.md` files that an agent reads from the root down to where it works: the stage `guides` of `verify`.
A folder of `xtask`: the stage `guides`, and what `cargo xtask gen` writes into a hub.

## Rules

- **A hub keeps its order and its allowance:** a header, then `## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers`, each left out when it does not apply. No notes, no history, no dates. The root holds 100 lines and 1,200 tokens at most, and `class.rs` gives each other class its own. Held by `GUIDE-002` and `GUIDE-003`.
- **Every hub holds its class's allowance, its fixed form and its generated lines, and what it names resolves,** so that what an agent reads stays short and true. `mod.rs` states each id, `GUIDE-001` to `GUIDE-003`, and `class.rs` the classes and where a hub is owed; `gen` writes a hub's first line and its map, and `GUIDE-003` finds a stale one. Held by `../../../tests/verify/guides/`, and by the tests of this folder.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/guides/)'  # this folder's tests and its recorded cases
cargo xtask gen  # writes each hub's first line and its map; `--check` names a stale hub
```
