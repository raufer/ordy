The lints on the hubs, the `AGENTS.md` files that an agent reads from the root down to where it works: the stage `guides` of `verify`.
A folder of `xtask`: the stage `guides`, what `cargo xtask gen` writes into a hub, and below the lints on every guide.

## Rules

- **A hub keeps its order and its allowance:** a header, then `## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers`, each left out when it does not apply. The root holds 100 lines and 1,200 tokens at most, and `class.rs` gives each other class its own. Held by `GUIDE-002` and `GUIDE-003`.
- **A hub holds no notes, no history and no dates:** it says what holds now. `GUIDE-003` refuses a section of another name and `GUIDE-005` a date; a reviewer reads the rest.
- **A hub is Markdown, and a file of its own:** `markdown.rs` reads it through a CommonMark parser, as it renders, and raw HTML or a symbolic link is a finding of `GUIDE-003`. Held by `markdown/tests.rs`.
- **A lint id resolves in the tool's one table, `../../lints.rs`, and nowhere else,** so that no guide cites a lint that the tool does not report. A word of a family of `FAMILIES` there is a lint id; a change that brings a lint adds its row, and its family when new. Held by `GUIDE-001`, and by `../../../tests/verify/table/census.rs`: a row has a case that must fail, and names a hub that states its id.
- **Every hub holds its class's allowance, its form and its generated lines, what it names resolves among the files that git holds, as what the files of `TOP_FILES` in `roster.rs` name does, and no `CLAUDE.md` sits beside it,** so that what an agent reads stays short and true. `mod.rs` states each id, and `gen` writes a hub's first line and its map. Held by `GUIDE-001` to `GUIDE-003` and `GUIDE-009`, in `../../../tests/verify/guides/`.
- **What a guide names as holding a rule is there:** a name in small letters with a `_`, after `held by` on their line or in a column that those words head, is one that a line of code holds, outside `upstream/`, a lint of `[workspace.lints]`, or a key before `of` and its file, so that no rule names a holder that is gone. `claims/held.rs` states the form. Held by `GUIDE-001`, in `claims/held/tests/`.

## Map

<!-- begin generated map -->
- [`skills/`](skills/AGENTS.md): the lints on the guides that are no hub: `GUIDE-004`, and what an agent always reads.
- [`standing/`](standing/AGENTS.md): the lints that keep what a guide says true: `GUIDE-005`, `GUIDE-007` and `GUIDE-011`.
- [`words/`](words/AGENTS.md): the lints on a hub's words, read from its `## Language`: `WORD-002` and `WORD-003`.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p xtask -E 'test(/guides/)'  # this folder's tests and recorded cases
```
