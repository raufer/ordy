Where the secret scanner's findings stand in the commits that a run judges: `cargo xtask scanned`.

## Rules

- **The scanner reads the commits as one stream on its standard input, from an empty folder, with the one configuration that the job `scan` writes,** so that no file and no comment of a change loosens it: `git log -p --text -m --unified=2147483647` of the range, with merges, binary files and messages as text and each changed file whole. The configuration is the scanner's rules and one more, the line that opens a private key; it allows a pattern only by the false line's own form, with its reason: today, none. The canary comes first, in that form. A start unknown to git, a range of no commit, a stream not read whole, and an end neither clean nor a match are red. Held by `../../../tests/verify/ci/hardening/scan.rs` and the row `scan` of `JOBS` in `../plan.rs`.
- **The scanner reads its input in pieces of about a hundred thousand bytes:** a match of several lines under another of its rules that lies across the end of a piece, and a key's body added far below an opening line that the base holds when the two fall in different pieces, are not found.
- **The scanner is the base's, its exit decides, and only the base's tool may say that a match is a note:** the job installs the scanner alone, from the base's table of archives, onto no path; a base with no row takes the change's, with a warning. On a match the job builds the base's tool, and is green only if it says that the change adds none. A scanner that the change brings meets the canary in the last step. Held by the same `scan.rs` and `scan_brought.rs`.
- **A match is a finding when the commit adds any line of its span, and a note, red on no run, only when it adds none.** A commit adds a line of its header or message and a line marked as added; a merge, only when its difference against every parent adds it. It adds no line that it removes or leaves, wherever in the file. A line with no mark is taken for added. No finding shows the text or a file whose name was matched; a note is a line of the summary and a warning. Held by `stream/tests.rs`, `../../../tests/verify/ci/hardening/scanned.rs` and `scanned_edges.rs` beside it.

## Commands

```sh
cargo xtask scanned --stream stream.txt --report found.json
cargo nextest run -p xtask -E 'test(/scan/)'
```
