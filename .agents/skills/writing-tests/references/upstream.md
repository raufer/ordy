# Learning from the upstream tests

How the published tests of grimp and import-linter are read before ours are written. Open this when a change first builds an area of function that either library has, and when you move a row of the ledger.

[`upstream/`](../../../../upstream/AGENTS.md) holds the two suites, each at the commit of its pin, and [`upstream/ledger.toml`](../../../../upstream/ledger.toml) holds one row for each of their test functions. They are no tests of ours: no file of a copy is edited, and none is run. The hub there states the rules of the copies, the pins and the ledger; this page says what a writer does with them.

## Read them first

**The upstream tests of an area are read before ours are written,** so that importa starts from every case that the two libraries already hold.

1. **Find the area's rows.** The ledger has one section for each upstream test file, `[<copy>."<file>"]`, and one row for each test function in it. Search the sections for the area's words: the shortest chain between two modules is `[grimp."tests/unit/application/graph/test_chains.py"]`, and a contract of layers is a file of each copy named `test_layers.py`.
2. **Read each test in its copy,** with the assets and the helpers that it reads. Note three things of each: what it is given, the answer that upstream expects, and the edge that it is after.
3. **Read the page of the area** beside them. For each upstream answer, the page states the same, states another, or is silent. A silent page gains its statement first: [`writing-the-specification`](../../writing-the-specification/SKILL.md).

Held by nothing yet.

## Write ours in our form

**A test of ours is written in this repository's form, from what the upstream test shows,** so that it reads as every other test here, and holds what the page states.

- **A free function, its doc in three parts, exact values from the page:** [`form.md`](form.md). The copies group many of their tests in classes, as the ledger's keys of the form `<Class>::<test>` show; ours are never grouped so.
- **A parametrised upstream test** is one test of ours that goes through its members and says what they are, or one test for each member where the members differ in what is expected: [`proving-a-check.md`](proving-a-check.md#a-list-member-by-member-a-range-at-both-ends).
- **The input is built as the page spells it.**
- **The upstream test's row names the test of ours either way,** whether ours was written afresh or follows the upstream test closely.

Held by nothing yet, for the form; by `UPSTREAM-001`, for the row, as the next section says.

## What a test of ours carries of a copy

**Where a test of ours carries upstream's own text or data, that file or block keeps its project's licence and its notice, and is never relicensed,** so that its authors stay named, and the repository's own licence is never put on what is theirs.

The two projects publish their tests under a licence that allows this, with its notice kept. So a table of cases or a file of data that is taken from a copy states its project's licence and copyright line, as the copies themselves do: on a line of its own where it can carry a comment, or as an entry of [`REUSE.toml`](../../../../REUSE.toml) beside the copies' entries. Keep what is carried in a file of its own where you can, so that one entry covers it whole. The licence's text is [`LICENSES/BSD-2-Clause.txt`](../../../../LICENSES/BSD-2-Clause.txt).

Held by the stage `reuse`, for a file that states no licence at all. Nothing holds that what was taken from a copy states its project's licence, and not the repository's: that is the writer's to make true, and a reviewer's to read.

## Point the row at the test

**A row leaves `not yet covered` in the change that adds the test of ours that covers it, and names that test,** so that the ledger says at every commit what is held.

```toml
{ state = "covered", path = "<a file of this repository>", test = "<a test in that file>" }
{ state = "does not apply", reason = "<why, in a full sentence>" }
```

- **`path`** is the file from the root. **`test`** is a Rust test by the `mod`s around it and its own name, joined with `::`, or a Python test as pytest names it.
- **`covered`** means that our test holds what the upstream test holds. Where several of ours do, name the one that holds its main outcome.
- **`does not apply`** means that the upstream test holds nothing that importa does, and its reason says why in a full sentence. It is never a way to put a row aside.
- **A row never goes back to `not yet covered`,** and no file of a copy changes in a change that does not move its pin.

Exemplar: the rows of [`upstream/ledger.toml`](../../../../upstream/ledger.toml) that do not apply, each with its reason.

Held by `UPSTREAM-001`, in the stage `upstream`: `a_row_marked_covered_that_names_no_test_is_a_finding_at_the_row`, `a_row_gone_back_to_not_yet_covered_is_a_finding_at_the_row` and `a_file_of_a_copy_changed_without_its_pin_is_a_finding_at_the_file`, in [`tools/xtask/tests/verify/upstream.rs`](../../../../tools/xtask/tests/verify/upstream.rs). The lint holds that a covered row names a test that the repository holds, and that no row goes back. It does not judge whether that test holds what the upstream test holds, nor whether a row was moved when its test arrived: both are the writer's to make true, and a reviewer's to read.

## Say what each taught

**The pull request says what each upstream test of the area taught,** so that the reading is on record, and a reviewer can read a row against its test.

Under Verification, one line for each row that the change moves, of one of three kinds:

| What the upstream test taught | What the line says | The row |
|---|---|---|
| nothing that the page lacked | the test of ours that holds the same | `covered` |
| a case that we lacked | the statement that the page gained, and its test | `covered` |
| an edge that we handle otherwise | what upstream expects, what importa gives, and why | `does not apply`, with that reason; a test of ours holds importa's answer |

An upstream test may state what a rule of this repository refuses. `TestFindShortestChain::test_demonstrate_nondeterminism_of_equal_chains`, in the copy of grimp, shows that two chains of equal length may come back in either order; here no answer depends on order, as the root [`AGENTS.md`](../../../../AGENTS.md) says. A row of that kind is an edge handled otherwise, and its line gives the rule.

Held by nothing yet.

## Beyond parity

**Parity is the floor: an area closes with what importa holds that its upstream tests do not,** so that covering the ledger is where an area starts, and never where it ends.

When the area's rows are settled, list what its page states that no upstream test of the area asserts, hold each with a test, and say each in the pull request. Three things hold in every area, since each is a rule of this repository and none is a row of the ledger:

- **An expected value comes from a page,** so a test of ours writes out the whole answer, where its upstream test may assert a part: [`form.md`](form.md#the-exact-value-from-the-page).
- **No answer depends on order,** so where upstream leaves an answer to chance, the page fixes it, and a test of ours writes that one answer out.
- **What a caller of `importa` observes is one published line,** whose schema, bounds and refusals are held by the census of [`crates/faces/cli/tests/it/census.rs`](../../../../crates/faces/cli/tests/it/census.rs). No upstream test stands for them.

Held by nothing yet.

## Commands

```sh
cargo xtask verify  # `UPSTREAM-001`, among its stages
cargo nextest run -p xtask -E 'test(/^upstream::/)'  # the tests and the recorded cases of `UPSTREAM-001`
```
