The upstream lint, `UPSTREAM-001`: holds the ledger of `upstream/` to the copies beside it, each copy to its pin, and both to the base of a change.
A folder of `xtask`: the stage `upstream`.

## Rules

- **The ledger of `upstream/` accounts for every test function of the copies, and its rows not yet covered never rise without a moved pin,** so that parity with the two libraries is never lost in silence: `UPSTREAM-001` holds each row to a test function of its copy, a covered row to a test of this repository, each copy to its pin, and both to the base of the change. `mod.rs` says what it holds; ast-grep reads a copy of each text under the tool's own configuration, and a file with no answer is a failed tool. Held by `../../tests/verify/upstream.rs` and the files of `../../tests/verify/upstream/`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^upstream::/)'  # the upstream lint: its tests and its recorded cases
```

## Pointers

- [`../../../../upstream/AGENTS.md`](../../../../upstream/AGENTS.md), the copies, the ledger and their rules
