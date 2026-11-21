Prepares a release from the waiting files, and holds `CHANGELOG.md` to the releases' entries.

## Rules

- **`cargo xtask release` is a maintainer's command, and it alone writes a release's data,** so that `verify` rewrites nothing: the version's entry under `releases/`, the removal of each file that it gathered, `CHANGELOG.md`, and the program's version where its manifest states it. What it cannot number it refuses, with nothing written. Held by `../../../tests/verify/changelog/release/`.
- **The first release carries the version that the program's manifest states; a later one is the next minor when a waiting file breaks or `--minor` asks, and else the next patch,** counted from the program's version and above every entry, since a number is never used twice. Held by `command/tests.rs`.
- **With no waiting file there is no release, but with `--empty`,** so that the command run twice writes nothing the second time. A pre-release gathers nothing, and the command prepares none.
- **The day is the one that `--day` gives,** so that nothing here reads a clock.
- **Each entry has its form, and `CHANGELOG.md` is what the entries give** (`CHANGE-003`), so that nobody edits either; with no entry there is no page. The stage `changelog` gives the findings. Held by `entry/tests.rs` and `held/tests.rs`.
- **The command and the lint have cases recorded from real runs** under `../../../tests/verify/cases/changelog/`, replayed by `../../../tests/verify/changelog/release/`.

## Commands

```sh
cargo xtask release --day 2026-11-21  # gather the waiting files into the release of that day
cargo xtask release --day 2026-11-21 --minor  # the same, as the next minor
cargo xtask release --day 2026-11-21 --empty  # a release that gathers no file
```
