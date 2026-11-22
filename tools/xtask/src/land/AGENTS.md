Judges a pull request and lands it on `main`, squashed at the head that was judged: `cargo xtask land`.

## Rules

- **The judge is `main`'s:** `land` runs only as the own build, in a `target/` that is no link, of a checkout whose code is `main`'s tip, no index flag hiding a change, and reads the check at that tip from git, so that no branch judges itself; a program put into its `target/` by hand is not seen. Held by `../../tests/verify/land/`.
- **`land` decides apart from applying, and each reason that holds a change is a `[land]` finding,** so that the answer is tested as a value: only `land` without `--check` merges, naming the judged head. Held by the same tests.
- **GitHub is reached through `gh` alone, on the one `System`, under the caller's token,** so that tests run on recorded answers; no call has a time limit, so a hung `gh` hangs `land`. `doctor` holds `gh` where present (`PIN-001`). Held by the same tests.
- **The reasons and their order are the table of `mod.rs`, and the message is the one `message.rs` states,** so that each has one home. Held by the same tests and `tests/message.rs`.
- **A record line is read in the form of `REVIEW.md`,** which `tests/review.rs` reads there, so that the standard keeps one home.
- **The held paths are `held::paths`,** held to `GOVERNANCE.md` and `.github/CODEOWNERS` by `tests/held.rs`: each settings file wherever its program reads it, by the search that `held.rs` cites, with `Cargo.toml` and `python/pyproject.toml` whole. A `conftest.py` is code: the stage `pytest` counts a suite's tests against its files.
- **A change to a held path lands only when `## Review` holds two record lines and the last is of the judged head,** so that two reads by agents that did not write it, the last of what lands, stand where a person's approval would: no approval is asked, and `.github/CODEOWNERS` gates nothing. Held by `../../tests/verify/land/held.rs`.
- **`land` starts no workflow, waits for nothing, opens no pull request, approves nothing, updates no branch, and takes no option that weakens a reason:** the caller waits for CI and runs it again. Held by `tests/parse.rs`, for the options.

## Commands

```sh
cargo xtask land --check 83  # judges pull request 83, and merges nothing
cargo xtask land 83  # judges it, and squashes what nothing holds
cargo nextest run -p xtask -E 'test(/land::/)'  # its tests, on recorded answers
```
