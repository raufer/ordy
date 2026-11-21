What a change affects in the Rust workspace: which crates, and so which tests.
A folder of `xtask`: the crates that a changed file affects, and the files that each crate's source reads.

## Rules

- **A changed file affects the crate that holds it and each crate whose source reads it, and every test of those crates runs,** the unit tests, the integration tests and the doc tests, so that no edit passes with the tests that read it unrun. Held by `tests.rs` and `../../tests/verify/selection/reads.rs`.
- **A path is followed as far as its literals go; a read that a rule cannot follow to its end is a read of the folder where its literals end, and of the crate's own folder where there are none; and a folder that a crate reads is every file under it,** so that a read is never taken for narrower than the source can reach. `follow.rs` states the forms that are followed, and what a reader of syntax does not see. Held by `tests.rs` and `../../tests/verify/selection/reads/sample.rs`.
- **A read that names the repository's top, or that was not followed to its end, is said in the note of the tests' stage whenever it holds a changed file of no crate or of another crate,** so that its cost is seen where it arises. Held by `../../tests/verify/selection/reads.rs`.
- **A file of the workspace's build affects every crate, and so does a change whose readers were not read or cannot be;** a file that no crate holds or reads, and that the build does not read, affects none. A row of `WORKSPACE_FILES` is a file that the build, the lints or the run of every crate's tests read, never one that only a crate's source reads. Held by `tests.rs`.
- **A context is made by `Context::measure` wherever a change is judged by its crates:** it reads the change and its readers together, and a context given its change by hand has read none, so that its change affects every crate. Held by `a_context_that_is_given_its_change_by_hand_affects_every_crate` of `tests.rs`, and for the hook's stop and `verify --fast` by `../../tests/verify/selection/reads.rs`.
- **The crates that depend on an affected one are not affected,** for the reason `../stages/mod.rs` gives.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^affected::/) | test(/selection::reads/)'  # this part's tests
```
