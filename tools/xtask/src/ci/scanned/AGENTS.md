Where the secret scanner's findings stand in the commits that a run judges: `cargo xtask scanned`.

## Rules

- **The scanner reads the commits as one stream on its standard input, from an empty folder, with the one configuration that the job `scan` writes,** so that no file and no comment of a change loosens it: `git log -p --text -m --unified=2147483647` of the range, where a merge's diffs, a binary file and a message are text and each changed file stands whole: a match may open far above the line added. Its canary comes first, in that form: a token in a binary file and a key that opens ten lines above its body. A start unknown to git, a range of no commit, a stream not read whole, and an end neither clean nor a match are red. The configuration allows a pattern only by the false line's own form, with its reason; today, none. Held by `../../../tests/verify/ci/scripts.rs`, `../../../tests/verify/ci/hardening/scan.rs`, and the row `scan` of `JOBS` in `../plan.rs`.
- **The scanner is the base's, its exit decides, and only the base's tool may say that a match is a note:** the job installs the scanner alone, from the base's table of archives, onto no path; a base with no row takes the change's, with a warning. On a match the job builds the base's tool, and is green only when that tool says that the change adds none of it; one that does not build, or knows no `scanned`, leaves the match red. Held by the same `scan.rs`.
- **A match is a finding when the commit adds any line of its span, and a note, red on no run, only when it adds none:** the change that takes a secret out must be able to pass. A commit adds a line of its header or message and a line marked as added; a merge, only when its difference against every parent adds it. It does not add a line that it removes or leaves, wherever in the file. A line with no mark is taken for added. A finding names commit, file and line, never the text or a file whose name was matched; a note is a line of the summary and a warning. Held by `stream/tests.rs`, `../../../tests/verify/ci/hardening/scanned.rs` and `scanned_edges.rs` beside it.

## Commands

```sh
cargo xtask scanned --stream stream.txt --report found.json  # in CI, by the base's tool: where each match stands
cargo nextest run -p xtask -E 'test(/scan/)'  # the placing and the job's scripts, held
```
