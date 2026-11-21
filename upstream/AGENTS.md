The published tests of grimp and import-linter, each at a pinned commit, and the ledger that accounts for every one of their test functions.
A member outside the workspace: no file of a copy is importa's code, and none is run. importa is held to parity with the two libraries, and the author of an area reads its upstream tests first. grimp also has tests in Rust beside its source, which are read upstream and are not in the ledger.

## Rules

- **A copy is never edited:** its files are another project's, byte for byte as the commit of its pin holds them, so that what importa is measured against is what upstream published. `UPSTREAM-001` refuses a change to a file of a copy in a change in which the copy does not move.
- **A copy holds its project's licence and its authors' notice beside its tests:** the project's `LICENSE` and its list of authors, each at its own path, and in `REUSE.toml` the licence `BSD-2-Clause` under the project's own copyright line, with no line added to a copied file, so that nothing is relicensed and its contributors stay named. The stage `reuse` refuses a file with no licence, and `UPSTREAM-001` a change to a copied file.
- **A copy moves when the `commit` of its pin changes, with its `tag`, in a change of its own, which brings the copy to that commit and adds a row for each test that the commit brings,** so that the copy and the ledger never part. `PIN.toml` states the `repository`, the `tag` and the `commit`, and under `omitted` each file of the commit's `tests/` that the copy leaves out, with its `bytes` and its `sha256`, so that anyone can complete the copy. `UPSTREAM-001` refuses the pin of a copy that does not read so, a copy that holds a file its pin leaves out, and a `commit` that changes under a `tag` that stands.
- **The pin of a copy whose `commit` stands unlocks one file for each entry that its `omitted` gains or loses, and nothing else:** an entry gained lets its file leave, an entry lost lets it come, and the `repository`, the `tag` and each entry's `bytes` and `sha256` stand with the commit, so that a change to a pin that leaves its `commit` as it was moves no copy. Held by `UPSTREAM-001`.
- **Every test function of a copy has one row, and every row names a test function that its copy holds,** so that no upstream test goes unaccounted for. A test function is a function whose name opens with `test`, at the top of a file named `test_*.py` or `*_test.py` or in a class, and in no other function; its name is pytest's without parameters, after its classes. Held by `UPSTREAM-001`.
- **A row leaves "not yet covered" once:** in the change that adds the test of importa that covers the upstream test, named by its file and its name, or that gives the reason the upstream test does not apply. It never goes back, and it is removed only once its copy no longer holds its test; the rows of a copy that are not yet covered grow only in the change in which the copy moves. Held by `UPSTREAM-001`, which refuses a covered row that names no test of this repository.

## Map

- `grimp/`: grimp's `tests/`, `LICENSE` and `AUTHORS.rst`, at the commit of [`grimp/PIN.toml`](grimp/PIN.toml).
- `import-linter/`: import-linter's `tests/`, `LICENSE` and `import-linter/docs/authors.md`, at the commit of [`import-linter/PIN.toml`](import-linter/PIN.toml).
- [`ledger.toml`](ledger.toml): the ledger; its first lines say what a row is.

## Language

Owns:

- **copy**: one project's tests as the commit of its pin holds them, in a folder of their own.
- **moved**: said of a copy whose pin states another `commit` than the base's, or for which the base holds no pin.
- **ledger**: `ledger.toml`, which holds one row for each test function of the copies, with its state.
- **covered**: the state of a row that names the test of importa which holds what the upstream test holds.
- **does not apply**: the state of a row whose upstream test holds nothing that importa does, with the reason.
- **not yet covered**: the state of a row for which neither is yet so.

Reads from [`../tools/xtask/AGENTS.md`](../tools/xtask/AGENTS.md): pin, written here "the pin of a copy": the repository, the tag and the commit that a copy is taken at, and each file of that commit that the copy leaves out, as the four keys of its `PIN.toml` state them: `repository`, `tag`, `commit` and `omitted`.

Never says: vendored, for a copy; skipped or ignored, for a row that does not apply.

## Commands

```sh
cargo xtask verify  # `UPSTREAM-001`, among its stages
cargo nextest run -p xtask -E 'test(/^upstream::/)'  # the tests and the recorded cases of `UPSTREAM-001`
git -C <a clone of the pin's repository> archive <commit> LICENSE <its list of authors> tests | tar -x -C upstream/<copy>  # brings a copy to a commit
```

## Pointers

- [`../tools/xtask/src/upstream/mod.rs`](../tools/xtask/src/upstream/mod.rs), what `UPSTREAM-001` reads and holds
- [`../LICENSES/BSD-2-Clause.txt`](../LICENSES/BSD-2-Clause.txt), the copies' licence
