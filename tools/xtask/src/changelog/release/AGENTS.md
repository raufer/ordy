Prepares a release from the waiting files, and holds `CHANGELOG.md` to the release entries.

## Rules

- **`cargo xtask release` is a maintainer's command, begun on a tree that is as its commit holds it,** so that no file is gathered twice: it writes the version's release entry, removes the files gathered, writes `CHANGELOG.md`, raises each number where the tree states one, and brings both lock files in line. The tree that it leaves must pass the whole `cargo xtask verify`, the wheel's stage too, so no test states the version: each reads the workspace's manifest. What it cannot read or number it refuses, with nothing written; a step that fails names what the run wrote and the commands that restore the tree. Held by `../../../tests/verify/changelog/release/`.
- **The first release carries the program's version; a later one is the next minor when a waiting file breaks or `--minor` asks, else the next patch,** above every release entry and of no earlier day; from 1.0 on none is numbered. Held by `command/tests.rs`.
- **`--alpha` makes an alpha of the release that it would be, `MAJOR.MINOR.PATCH-alpha.N`, and the release after it is that one,** as [the versioning page](../../../../../docs/versioning.md) states. Held by `command/tests.rs`, `version/tests.rs`, `numbers/tests.rs`, `held/tests.rs` and `../../../tests/verify/changelog/release/built.rs`.
- **With no waiting file there is no release, but with `--empty`,** so that a second run writes nothing. The day is the one that `--day` gives: nothing here reads a clock.
- **Each release entry has its form, a patch's holds no change that breaks, `CHANGELOG.md` is what they give, and the program's version is the newest one's** (`CHANGE-003`). `cargo xtask gen` writes `CHANGELOG.md`, by the writer that the command uses, and no text gives it a construct of Markdown. Held by `entry/tests.rs` and `held/tests.rs`.
- **A release entry is history** (`CHANGE-004`): a change alters and removes none, adds one at most, above the rest, no file waiting; it alone answers for a waiting file removed, each of its changes held as a waiting file is (`CHANGE-001`). Held by `history/tests.rs`, `added/tests.rs`.
- **No link is read through,** under `changes/`, under `releases/` or in place of `CHANGELOG.md`.
- **The command and the lints have cases recorded from real runs** under `../../../tests/verify/cases/changelog/`: a patch and a minor among them, each with both lock files found in line.

## Commands

```sh
cargo xtask release --day 2026-11-21  # the release of that day
cargo xtask release --day 2026-11-21 --minor  # the same, as the next minor
cargo xtask release --day 2026-11-21 --alpha  # an alpha of that release
cargo xtask gen  # writes `CHANGELOG.md` again
```
