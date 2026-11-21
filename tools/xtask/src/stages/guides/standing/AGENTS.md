The lints that keep what a guide says true: `GUIDE-005`, `GUIDE-007` and `GUIDE-011`.
A folder of the stage `guides`: the first two lints read every guide, a hub and each skill, pattern and rule card; the third reads a change against its base.

## Rules

- **A guide's prose holds no calendar date, no to-do mark and no promise,** so that a guide says what holds now: when a thing happened belongs to its commit's message, and what is owed to an issue. Refused: a year of four digits with a month and a day, joined by one `-`, `/` or `.`; an English month's name, or its first three letters, beside a day or before a year; `TODO`, `FIXME` and `XXX` as words; `coming soon`, `not yet implemented` and `will be added`, in any case. A code block and a code span are not read, and a version, a year alone and a month alone are no date. Held by `GUIDE-005`, in `prose.rs`.
- **No guide prescribes a run of a whole tier,** since an agent runs what its change affects and `ci-ok` runs the rest: `cargo xtask verify --all`, or `cargo test`, `cargo t` or `cargo nextest run` with `--workspace`, with `--all`, or naming no crate. The guard of `../../../hook/shell.rs` judges the command, so that a guide teaches nothing that the guard refuses. A guide prescribes a command on a line of a code block and in a code span under `## Commands`; a code span of prose elsewhere only names one, which is how a rule forbids it. Not held: a whole tier prescribed in the prose of another section, and the tests of the Python member. Held by `GUIDE-007`, in `tiers.rs`.
- **A change that removes or moves a file brings the hub nearest above it,** so that no hub describes a part as it was. Where the hub says nothing that the change makes false, a commit of the branch carries `Guides-Ack: <hub's path>, <reason>`, and one trailer answers for every file under that hub. Git's own pairing says which file moved, and a moved file owes the hub above its new place too. Not held: a file under a folder named `tests`, or named `tests.rs`, which is `TEST-016`'s; a file under `upstream/`, which is `UPSTREAM-001`'s; a file under `changes/`, which is `CHANGE-002`'s; and a public name renamed in a file that stays. Held by `GUIDE-011`, in `moved.rs`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/standing/)'  # this folder's tests
```
