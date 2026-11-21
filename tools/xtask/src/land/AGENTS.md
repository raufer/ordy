Judges a pull request and lands it on `main`, squashed at the head that was judged: `cargo xtask land`.

## Rules

- **`land` decides apart from applying,** so that the verdict is tested as a value: `judge::verdict` gives it, and only `land` without `--check` carries it out, by one squash that names the judged head, so a push after the reading lands nothing. Held by `../../tests/verify/land/`.
- **GitHub is reached through `gh` alone, on the one `System`,** so that every test runs on recorded answers: under the environment's token, `land` minting none and reading no key; `doctor` holds `gh` at its least version (`PIN-001`). Held by the same tests.
- **What holds a pull request, in order, and what is read of GitHub for each, is the table of `mod.rs`,** with what GitHub does not give. Held by `../../tests/verify/land/reasons.rs` and `owners.rs`.
- **The squashed commit's message is `land`'s alone,** the title and number, the text of `## Task`, the kept trailers and the co-authors, and nothing else, so that `main` reads one form. Held by `tests/message.rs` and `../../tests/verify/land/landing.rs`.
- **A record line is read in the form of `REVIEW.md`, and a test reads the form from that file,** so that the standard keeps one home. Held by `tests/review.rs`.
- **The held paths are `held::paths` and nothing else,** the one function that a reader calls, held to `GOVERNANCE.md` by `tests/held.rs`; the root `Cargo.toml` is held whole, since a path cannot tell its `[workspace.lints]`.
- **Until `main` holds a file of code owners, a change to a held path does not land:** it is merged by hand after an independent read, and the file arrives with the change that makes the list of the files that judge a change whole. Its owners are read as a whole, not by path: with one owner, GitHub's reading.
- **`land` starts no workflow, waits for nothing, opens no pull request, approves nothing, updates no branch, and takes no option that weakens a reason:** the caller waits for CI and runs it again. Held by `tests/parse.rs`, for the options.

## Commands

```sh
cargo xtask land --check 83  # judges pull request 83: the message it lands with, or each reason that holds it
cargo xtask land 83  # judges it, and squashes it at the judged head
cargo nextest run -p xtask -E 'test(/land::/)'  # its tests, on recorded answers
```
