Holds the changelog as data: the files of `changes/`, the table of surfaces and what a change owes.
A folder of `xtask`: the stage `changelog`, and the table of surfaces that it reads; below it, `cargo xtask release`, which refuses as `[release]` what it cannot read or number.

## Rules

- **A file of `changes/` has its form,** which `../../../../docs/versioning.md` gives, so that a release gathers the files as they are (`CHANGE-001`). Held by the tests under `form/tests/`.
- **A change that alters or removes a surface's file, or alters a row's `files`, brings a file that names the surface,** so that what a script reads never changes unrecorded (`CHANGE-002`): `owed.rs` says what each change owes. Held by the tests under `owed/tests/`.
- **A file answers when the change adds it or alters what it says, as a reader reads it, and no change removes one,** so that a space, a mode, a name or a copy answers nothing. Two removals are no finding: a release's, of the files that it gathers; and a waiting `added` file's, with the row of a surface that no release held. Held by the tests under `owed/tests/`.
- **`../../surfaces.toml` is the versioning page's table as data, and it accounts for the folders that it names** (`[surfaces]`): each file with the same ending, directly in the folder of a stable surface's file, is one that a row names; each path names a file; no part of a path is a link. A folder that held no surface's file, and the files beside a surface in preview, are review's to see. Held by the tests under `surfaces/tests/`, by `census/tests.rs`, and by `../../tests/verify/changelog/table.rs` for the page and for a row for every command.
- **Nothing is judged but the files that the table names, and no trailer lifts a finding,** so that a behaviour which no committed file states stays with the tests and with review.
- **Each lint has cases recorded from real runs** under `../../tests/verify/cases/changelog/`, replayed by `../../tests/verify/changelog/recorded.rs`; the stage reads the change through `Context::against`.

## Map

<!-- begin generated map -->
- [`release/`](release/AGENTS.md): prepares a release from the waiting files, and holds `CHANGELOG.md` to the releases' entries.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p xtask -E 'test(/changelog/)'  # the part's tests
```
