# The kinds of test, and where each lives

Open this before you write any test: it says which kind the behaviour needs, and where that kind sits.

## The kinds

| Kind | Where | What it is for | Exemplar |
|---|---|---|---|
| a unit test | in its concept's folder, in `tests.rs`; in `tests/`, a file for each area, once that file would pass 500 lines | one behaviour of one concept, through the function that its caller calls | [`crates/faces/cli/src/line/tests.rs`](../../../../crates/faces/cli/src/line/tests.rs); [`crates/formats/src/output/tests/`](../../../../crates/formats/src/output/tests/mod.rs) |
| an integration test | the crate's one binary, `tests/it/`, a file for each concern under its `main.rs` | the crate through its public surface | [`crates/faces/cli/tests/it/`](../../../../crates/faces/cli/tests/it/main.rs) |
| a host's test | the host's `tests/it/` | the built program as a caller meets it: its two streams and its exit status | [`crates/hosts/importa/tests/it/process.rs`](../../../../crates/hosts/importa/tests/it/process.rs) |
| a doc test | the `# Examples` of a public item's doc comment | that the example a reader copies runs | [`crates/formats/src/lib.rs`](../../../../crates/formats/src/lib.rs) |
| a census | the crate's integration binary | every member of one list, held to what it declares | [`crates/faces/cli/tests/it/census.rs`](../../../../crates/faces/cli/tests/it/census.rs) |
| a planted case | beside the check that it proves | that the check finds a fault made on purpose | [`crates/faces/cli/tests/it/planted.rs`](../../../../crates/faces/cli/tests/it/planted.rs) |
| a golden | in a folder beside the test that compares it | the bytes of every answer, in each form | [`crates/faces/cli/tests/it/goldens/`](../../../../crates/faces/cli/tests/it/goldens/json/tree.json) |
| a recorded case | `tools/xtask/tests/verify/cases/` | a tool's real output, replayed on the fake machine | [`tools/xtask/tests/verify/cases/map/`](../../../../tools/xtask/tests/verify/cases/map/map-control.txt) |

A port's suite is one more kind, which the map states and no crate holds: a crate beside its port, whose word ends `-suite`, that only tests depend on (MAP-012).

## Where a unit test sits

**A concept's unit tests sit in its folder,** so that a change to the concept and the tests that hold it are read together. The folder's `mod.rs` declares them with `#[cfg(test)] mod tests;`.

**A unit test goes through the function that the concept's caller calls,** never through a private helper, so that the helper can change and the test still says what the concept does. The tests of [`crates/faces/cli/src/answer/tests.rs`](../../../../crates/faces/cli/src/answer/tests.rs) call `answer`, as the host does.

**A stand-in that only tests use sits beside them, behind `#[cfg(test)]`,** as [`crates/faces/cli/src/tree/stand_in.rs`](../../../../crates/faces/cli/src/tree/stand_in.rs) does.

## One integration binary

**A crate has one integration binary, `tests/it/`,** because each binary costs a link. A concern is one file under `tests/it/`, declared by a `mod` line of its `main.rs`.

An integration test may read a file that is committed beside it, as the goldens' test does, and a host's test starts the built program. A unit test does neither.

**A host's tests run the built program, and test nothing that a crate below already holds.** What a leaf answers is held by the face's own tests; the host's tests hold the process: what reaches each stream, and the status. The program runs with no variable but those the test sets, so that the caller's own environment never reaches it.

## The tool

The repository's own tool keeps its own layout. Its one binary is [`tools/xtask/tests/verify/`](../../../../tools/xtask/tests/verify/main.rs), which runs the three commands end to end on a fake machine, and its `main.rs` says where each kind of lint keeps its case. A unit test of the tool sits at the foot of its file, or in a `tests.rs` under a folder of the file's name, as [`tools/xtask/src/map/place/tests.rs`](../../../../tools/xtask/src/map/place/tests.rs) does.

## What runs them

`cargo xtask verify` runs every test of each crate that the change touches: the unit tests, the integration binary and the doc tests. A file of the workspace's build affects every crate, and a file of no crate none. The crates that depend on a changed one are run by CI. [`tools/xtask/AGENTS.md`](../../../../tools/xtask/AGENTS.md) states the rule, and [`tools/xtask/src/affected.rs`](../../../../tools/xtask/src/affected.rs) what a changed file affects.
