The lints on the hubs, the `AGENTS.md` files that an agent reads from the root down to where it works: the stage `guides` of `verify`.
A folder of `xtask`: the stage `guides`, and what `cargo xtask gen` writes into a hub.

## Rules

- **A hub keeps its order and its allowance:** a header, then `## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers`, each left out when it does not apply. The root holds 100 lines and 1,200 tokens at most, and `class.rs` gives each other class its own. Held by `GUIDE-002` and `GUIDE-003`.
- **A hub holds no notes, no history and no dates:** it says what holds now. No lint holds this: `GUIDE-003` refuses a section of another name, and a reviewer reads the rest.
- **A hub is Markdown, and a file of its own:** `markdown.rs` takes its headings, links and code spans from a CommonMark parser, so that a hub is judged as it renders, and raw HTML or a symbolic link is a finding of `GUIDE-003`. Held by `markdown/tests.rs` and `../../../tests/verify/guides/markdown.rs`.
- **A lint id that a hub names resolves in the table of `lints.rs`, and nowhere else,** so that no hub cites a lint that the tool does not report: a word of a family of `FAMILIES`, the fixed list in that file, with three digits is a lint id, and a change that brings a lint adds its id to the table, and its family to the list where the family is new. Held by `GUIDE-001`.
- **Every hub holds its class's allowance, its fixed form and its generated lines, what it names resolves, and no `CLAUDE.md` sits beside it,** so that what an agent reads stays short and true. `mod.rs` states each id, `GUIDE-001` to `GUIDE-003` and `GUIDE-009`, and `class.rs` the classes and where a hub is owed; `gen` writes a hub's first line and its map, and `GUIDE-003` finds a stale one. Held by `../../../tests/verify/guides/`, and by the tests of this folder.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/guides/)'  # this folder's tests and its recorded cases
cargo xtask gen  # writes each hub's first line and its map; `--check` names a stale hub
```
