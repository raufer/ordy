The lints that keep what a guide says true: `GUIDE-005`, `GUIDE-007` and `GUIDE-011`.
A folder of the stage `guides`: two lints read every guide, and the third a change against its base.

## Rules

- **A guide's prose holds no calendar date, no to-do mark and no promise,** so that a guide says what holds now. Refused: a year, 1900 to 2099, with a month and a day, joined by one `-`, `/` or `.`; an English month's name, or its first three letters, beside a day or before a year; `TODO`, `FIXME` and `XXX` as words; `coming soon`, `not yet implemented` and `will be added`, in any case. A code block and a code span are not read, and there a version in calendar form, or a month's name beside a number, is written; any other version, a year alone and a month alone are no date. Held by `GUIDE-005`, in `prose.rs`.
- **No guide prescribes a command that the guard refuses to an agent,** a run of a whole tier first: an agent runs what its change affects, and `ci-ok` the rest. The guard of `../../../hook/shell.rs` judges, and a finding gives its reason. A guide prescribes a command on a line of a code block that states no language, a shell of that file's `SHELLS` or a shell's session, and in a code span under `## Commands`; a block of another language is an example, and a code span of prose elsewhere only names a command, which is how a rule forbids one. Not held: a command in another section's prose, PowerShell, which the guard does not read, the Python member's tests, and what the guard does not judge, as that file's head lists it. Held by `GUIDE-007`, in `tiers.rs`.
- **A change that removes or moves a file brings the hub nearest above it,** so that no hub describes a part as it was. Where the hub says nothing that the change makes false, a commit of the branch carries `Guides-Ack: <hub's path>, <reason>`, and one trailer answers for every file under that hub. Git's own pairing says which file moved, and a moved file owes the hub above its new place too. Not held: a file under a folder named `tests`, or named `tests.rs`, which is `TEST-016`'s; a file under `upstream/`, which is `UPSTREAM-001`'s; a file under `changes/`, which is `CHANGE-002`'s; and a public name renamed in a file that stays. Held by `GUIDE-011`, in `moved.rs`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/standing/)'  # this folder's tests
```
