Prepares a release from the waiting files, and holds `CHANGELOG.md` to the release entries.

## Rules

- **`cargo xtask release` is a maintainer's command, begun on a tree that is as its commit holds it,** so that no file is gathered twice: it writes the version's release entry, removes the files gathered, writes `CHANGELOG.md`, raises each number where the tree states one, and brings both lock files in line. The tree that it leaves must pass the whole `cargo xtask verify`, the wheel's stage too, so no test states the version: each reads the workspace's manifest. What it cannot read or number it refuses, with nothing written; a step that fails names what the run wrote and the commands that restore the tree. Held by `../../../tests/verify/changelog/release/`.
- **The first release carries the program's version; a later one is the next minor when a waiting file breaks or `--minor` asks, else the next patch,** above every release entry and of no earlier day; from 1.0 on none is numbered. After an alpha the next patch is the release that it leads to, and so is the next minor of an alpha of a minor. Held by `command/tests.rs` and `version/tests.rs`.
- **`--alpha` makes the release an alpha of the one that it would be, `MAJOR.MINOR.PATCH-alpha.N`, N one above that release's newest alpha,** so that an alpha leads to the release it names. It gathers, raises and writes as a release does, the Python package's three places in Python's spelling, `0.1.0a1`; its page says under its heading what an alpha promises, and a patch's break is judged against the newest release below it that is no alpha. No beta and no release candidate is prepared. Held by `command/tests.rs`, `numbers/tests.rs`, `held/tests.rs` and `../../../tests/verify/changelog/release/built.rs`.
- **With no waiting file there is no release, but with `--empty`,** so that a second run writes nothing. The day is the one that `--day` gives: nothing here reads a clock.
- **Each release entry has its form, a patch's holds no change that breaks, `CHANGELOG.md` is what they give, and the program's version is the newest one's** (`CHANGE-003`). `cargo xtask gen` writes `CHANGELOG.md`, by the writer that the command uses, and no text gives it a construct of Markdown. Held by `entry/tests.rs` and `held/tests.rs`.
- **A release entry is history** (`CHANGE-004`): a change alters and removes none, and adds one at most, above the rest; it alone answers for a waiting file removed, each of its changes held as a waiting file is (`CHANGE-001`). Held by `history/tests.rs`, `added/tests.rs`.
- **No link is read through,** under `changes/`, under `releases/` or in place of `CHANGELOG.md`.
- **The command and the lints have cases recorded from real runs** under `../../../tests/verify/cases/changelog/`: a patch and a minor among them, each with both lock files found in line.

## Commands

```sh
cargo xtask release --day 2026-11-21  # the release of that day
cargo xtask release --day 2026-11-21 --minor  # the same, as the next minor
cargo xtask release --day 2026-11-21 --alpha  # an alpha of the release it would be
cargo xtask gen  # writes `CHANGELOG.md` again
```
