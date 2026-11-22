What a change affects in the Rust workspace: which crates, and so which tests.
A folder of `xtask`: the crates that a changed file affects, and the files that each crate's source reads.

## Rules

- **A changed file affects the crate that holds it and each crate whose source reads it, and every test of those crates runs,** so that no edit passes with the tests that read it unrun. Held by `tests.rs` and `../../tests/verify/selection/reads.rs`.
- **A path is followed only in the forms that `follow.rs` states (a chain of `join` in `chain.rs`), as far as its literals go; a folder that a crate reads is every file under it; and a read is where its path leads, through every link.** The source of a target or of a build script is its crate's file. Held by the tests of `../../tests/verify/selection/reads/`.
- **A read that no form follows is taken for the repository's top, and the stage `source` refuses it where it stands,** so that the safe side is never what a run rests on. A read that is followed to the top is said in the note of the tests' stage. Held by `reads/refused.rs` and `reads.rs` of `../../tests/verify/selection/`.
- **A file of the workspace's build affects every crate, and so does a change whose readers were not read or cannot be;** a file that no crate holds or reads, and that the build does not read, affects none. A row of `WORKSPACE_FILES` is read by the build, the lints or the run of every crate's tests, never by a crate's source alone. Held by `tests.rs`.
- **A context is made by `Context::measure` wherever a change is judged by its crates:** one given its change by hand has read no source, so its change affects every crate. Held by `a_context_that_is_given_its_change_by_hand_affects_every_crate` of `tests.rs`, and for the hook's stop by `../../tests/verify/selection/reads.rs`.
- **The crates that depend on an affected one are not affected,** for the reason `../stages/standard.rs` gives.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^affected::/) | test(/selection::reads/)'  # this part's tests
```
