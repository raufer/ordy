Where the secret scanner's findings stand in the commits that a run judges: `cargo xtask scanned`.

## Rules

- **The scanner reads the commits as one stream on its standard input, from an empty folder, with the one configuration that the job `scan` writes,** so that no file and no comment of a change loosens it: the stream is `git log -p --text -m` of the range, in which a merge's diff, a file that git calls binary and a commit's message are text; the scanner knows no path to pass over, finds no list of findings to pass over, and honours no comment. It must find its canary first, through the same form. A commit to start from that git does not know, a range of no commit, and an end that is neither clean nor a finding are red. Held by the job's scripts in `../../../tests/verify/ci/scripts.rs`, by `../../../tests/verify/ci/hardening/scan.rs`, and by the row `scan` of `JOBS` in `../plan.rs`, due on every run.
- **A pattern is allowed only by a line of that configuration, of the false line's own form, with its reason beside it; never a path, never a rule switched off.** Today the configuration is the scanner's own rules and allows none. Held by `../../../tests/verify/ci/hardening/scan.rs`.
- **A finding names its commit, its file and its line, and never the matched text; a line that the change removes, or leaves as it was beside an edit, is a note,** so that a person knows where to look. Such a line is the base's, and the change does not add it: its match is red on no run, since the change that takes a secret out must be able to pass and `ci-ok` has no bypass. The note is seen: a line of the run's summary and an annotation, with the commit and the file. A file whose name was matched is not named. What cannot be placed is a failed tool. Held by `tests.rs` and by `../../../tests/verify/ci/hardening/scanned.rs`, on recorded runs under `../../../tests/verify/cases/scanned/`: a line that a commit adds, that only a merge brings, that a message holds, that a file's name is, and that a change removes.

## Commands

```sh
cargo xtask scanned --from main --to HEAD --report found.json  # in CI: where what the scanner reported stands
cargo nextest run -p xtask -E 'test(/scan/)'  # the placing and the job's two scripts, held
```
