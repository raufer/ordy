Known findings, and the two trailers: a finding that already exists may be recorded in `known.toml`, so that the list only shrinks, and a change that adds to the list, or removes, skips or loosens a test, needs a trailer that names what it admits.
A folder of `xtask`: the stage `known`.

## Rules

- **The known findings only shrink,** so that a finding let stand is seen until it is fixed: a finding in `known.toml` is not reported; a stale entry is `[known]`, and an added entry or a raised `size` is `KNOWN-001` until a commit's trailer names that entry and says why. A lint is listed only when a stage of `PRODUCERS` in `list.rs` names it among its `lints`, as only its entries can be found stale; a table of any other lint is `[known]`. Held by `../../tests/verify/known.rs`.
- **A test removed, skipped or loosened is `TEST-016` until a commit's trailer names that test and says why,** so that coverage never falls in silence; a rename is a removal, and a `mod` line removed or put under a skip takes the tests of its file with it. `facts.rs` says what a test, an oracle and a skip are, and what a reader of syntax does not see. Held by `../../tests/verify/weakened.rs`.
- **ast-grep reads a copy of each text and never a file of the tree, under the tool's own configuration, and every copy given owes an answer,** so that nothing a change puts in the tree makes the reader pass over a test; a file with no answer is a failed tool. Held by `../../tests/verify/known/reader.rs` and the `reader-` cases.
- **A trailer names the one entry or the one test it admits, and git's own parser reads it from the commits of the change,** so that nothing is admitted by a line that only looks like one. No trailer admits a suppression in code. Held by `../../tests/verify/known.rs` and `../../tests/verify/weakened.rs`.

## Commands

```sh
git commit -m '<subject>' -m 'Known-Finding: <LINT> "<key>" <reason>'  # admits one entry
git commit -m '<subject>' -m 'Test-Change: <path>::<test> <reason>'  # answers for one test
```
