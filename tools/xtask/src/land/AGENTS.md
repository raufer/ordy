Judges a pull request and lands it on `main`, squashed at the head that was judged: `cargo xtask land`.

## Rules

- **The judge is `main`'s:** `land` runs only from a checkout whose code is `main`'s tip, and reads the check and the code owners at that tip from git, so that no branch judges itself. Held by `../../tests/verify/land/`.
- **`land` decides apart from applying,** so that the verdict is tested as a value: only `land` without `--check` merges, by one squash that names the judged head. Held by the same tests.
- **GitHub is reached through `gh` alone, on the one `System`, under the caller's token,** so that every test runs on recorded answers; no call has a time limit, so a hung `gh` hangs `land`. `doctor` holds `gh` where it is present (`PIN-001`). Held by the same tests.
- **The reasons and their order are the table of `mod.rs`, and the message is the one `message.rs` states,** so that each has one home. Held by `../../tests/verify/land/reasons.rs` and `tests/message.rs`.
- **A record line is read in the form of `REVIEW.md`,** which `tests/review.rs` reads there, so that the standard keeps one home.
- **The held paths are `held::paths`,** held to `GOVERNANCE.md` by `tests/held.rs`: each settings file wherever its program reads it, by the search its own documentation states (the Cargo Book, Clippy's book, rustfmt's, the rustup book, GitHub's on code owners), and the root `Cargo.toml` whole.
- **Until `main` holds a file of code owners that names one user on every line, a change to a held path does not land:** it is merged by hand after an independent read, and the file arrives in a pull request that the maintainer approves.
- **`land` starts no workflow, waits for nothing, opens no pull request, approves nothing, updates no branch, and takes no option that weakens a reason:** the caller waits for CI and runs it again. Held by `tests/parse.rs`, for the options.

## Commands

```sh
cargo xtask land --check 83  # judges pull request 83: the message it lands with, or each reason that holds it
cargo xtask land 83  # judges it, and squashes it at the judged head
cargo nextest run -p xtask -E 'test(/land::/)'  # its tests, on recorded answers
```
