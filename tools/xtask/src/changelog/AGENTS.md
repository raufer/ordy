Holds the changelog as data: each file of `changes/` to its form, the table of surfaces to the tree, and a change to what it owes for the surfaces that it touches.
A folder of `xtask`: the stage `changelog`, and the table of surfaces that it reads.

## Rules

- **A file of `changes/` has its form,** so that a release gathers the files as they are (`CHANGE-001`). `form.rs` states the form, which `../../../../docs/versioning.md` gives. Held by the tests under `form/tests/`.
- **A change that alters or removes a surface's file brings a file that names the surface,** so that what a script reads never changes unrecorded (`CHANGE-002`). A row added owes a file of the kind `added`, a row removed one of the kind `removed`, and a file added under a row that stands owes nothing. Held by the tests under `owed/tests/`.
- **A file answers when the change adds it or alters what it says, and no change removes one,** so that a blank line, a mode or another name answers nothing. `base.rs` reads what the base held. Held by the tests under `owed/tests/`.
- **`../../surfaces.toml` is the page's table as data, and it accounts for the tree** (`[surfaces]`): under a folder of a surface's files, each file with the same ending is one that a row names, each path names a file, and none is a link. A table with a fault is `[surfaces]` too, and nothing is judged by it. Held by the tests under `surfaces/tests/`, by `census/tests.rs`, and `../../tests/verify/changelog/table.rs` for the page.
- **Nothing is judged but the files that the table names, and no trailer lifts a finding,** so that a behaviour which no committed file states stays with the tests and with review.
- **The stage reads the change through `Context::against`,** so that it judges the same under `--all`. Each judgment has a case recorded from a real run under `../../tests/verify/cases/changelog/`, replayed by `../../tests/verify/changelog/recorded.rs`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/changelog/)'  # this folder's tests and its recorded cases
```
