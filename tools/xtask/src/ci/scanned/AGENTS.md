Where the secret scanner's findings stand in the commits that a run judges: `cargo xtask scanned`.

## Rules

- **The scanner reads the commits as one stream, from an empty folder, with the one configuration that the job `scan` writes,** so that no file and no comment of a change loosens it: `git log -p --text -m --unified=2147483647`, each changed file whole. It is handed twice, and a match of either scan is a match: with an empty line after each line, so that no piece in which the scanner reads ends inside a line of 25,000 bytes or fewer, and plain, where a match of several lines is more often whole. The configuration is the scanner's rules and one more, the line that opens a private key; it allows a pattern only by the false line's own form: today, none. The canary comes first, both ways. A start unknown to git, a range of no commit, a stream not read whole, and an end neither clean nor a match are red. Held by `../../../tests/verify/ci/hardening/scan.rs` and `JOBS` in `../plan.rs`.
- **Three limits stay, by the scanner's pieces.** Not found: a match of one line inside a line longer than 25,000 bytes that lies across the end of a piece, so the run names each file with such a line; a match of several lines, under a rule other than the opening line's, that lies across the end of a piece in both scans; a key's body added below an opening line that the base holds, where the two fall in different pieces in both.
- **The scanner is the base's, its exits decide, and only the base's tool may say that a match is a note:** the job installs the scanner alone, from the base's table of archives, onto no path; a base with no row is red; the change's is never taken. A scanner that the change brings meets the canary in the last step. Held by `scan.rs` and `scan_brought.rs`.
- **A match is a finding when the commit adds any line of its span, and a note, red on no run, only when it adds none.** A commit adds a line of its header or message and a line marked as added; a merge, only when its difference against every parent adds it. A line with no mark is taken for added. No finding shows the text or a file whose name was matched. Held by `stream/tests.rs` and the `scanned*.rs` beside `scan.rs`.

## Commands

```sh
cargo xtask scanned --stream stream.txt --report found.json
cargo nextest run -p xtask -E 'test(/scan/)'
```
