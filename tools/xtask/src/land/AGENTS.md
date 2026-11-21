Judges a pull request and lands it on `main`, squashed at the head that was judged: `cargo xtask land`.

## Rules

- **`land` decides apart from applying,** so that the verdict is tested as a value: `judge::verdict` gives it from what GitHub answers, and only `land` without `--check` carries it out, by one squash that names the judged head, so a push between the reading and the merge lands nothing. Held by `../../tests/verify/land/`.
- **GitHub is reached through `gh` alone, on the one `System`,** so that every test runs on recorded answers; `gh` runs under the environment's token, and `land` mints none and reads no key. Held by the same tests.
- **What holds a pull request, in order, and what is read of GitHub for each, is the table of `mod.rs`,** with what GitHub does not give. Held by `../../tests/verify/land/reasons.rs` and `owners.rs`.
- **The squashed commit's message is `land`'s alone,** the title and number, the text of `## Task`, the kept trailers and the co-authors, and nothing else, so that a merge by hand is never needed for it. Held by `tests/message.rs` and `../../tests/verify/land/landing.rs`.
- **A record line is read in the form of `REVIEW.md`, and a test reads the form from that file,** so that the standard keeps one home. Held by `tests/review.rs`.
- **The held paths are `held::paths` and nothing else,** the one function that a reader calls; a test holds them to `GOVERNANCE.md`. Held by `tests/held.rs`.
- **`land` starts no workflow, waits for nothing, opens no pull request, approves nothing, updates no branch, and takes no option that weakens a reason:** the caller waits for CI and runs it again. Held by `tests/parse.rs`, for the options.

## Commands

```sh
cargo xtask land --check 83  # judges pull request 83: the message it would land with, or each reason that holds it
cargo xtask land 83  # judges it, and squashes it onto `main` at the head that was judged
cargo nextest run -p xtask -E 'test(/land::/)'  # the part's tests, and the command on recorded answers
```
