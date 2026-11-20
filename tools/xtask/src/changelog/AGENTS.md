Holds the changelog as data: every file of `changes/` to its form, and a change that moves a surface's pin to a file that names the surface.
A folder of `xtask`: the stage `changelog`, and the table of surfaces that it reads.

## Rules

- **A file of `changes/` has its form,** so that a release gathers the files as they are (`CHANGE-001`). `form.rs` states the form, which is the one that `../../../../docs/versioning.md` gives. Held by the tests under `form/tests/`.
- **A change that moves a surface's pin brings a file that names the surface,** so that no change to what a script reads goes unrecorded (`CHANGE-002`). No trailer lifts it, and nothing is judged but the pins: a change that moves no pin owes no file. Held by `owed/tests.rs`.
- **`../../surfaces.toml` is the page's table of surfaces as data,** with the files that pin each surface, so that the page and the lints name one set. A fault in it is `[surfaces]`, and nothing is judged by it. Held by `surfaces/tests.rs`, and by `../../tests/verify/changelog/table.rs` for the page.
- **A surface gains its row in the change that builds it,** in the table and in the page alike, so that a row never names what the tree lacks.
- **The stage starts no program, and reads the change through `Context::against`,** so that it judges the same under `--all`. Each lint has a case recorded from a real run under `../../tests/verify/cases/changelog/`, replayed by `../../tests/verify/changelog/`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/changelog/)'  # this folder's tests and its recorded cases
```
