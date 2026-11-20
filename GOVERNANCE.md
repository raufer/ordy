# Governance

importa has one maintainer today. This file says who decides what, so that you know how a change is reviewed here before you send one.

## What the maintainer approves

- **Each release.**
- **The versioning of the published formats:** what a version number promises, and when a format's own version changes.
- **Every change to the files that judge a change:** the workflows under `.github/workflows/`, the tool in `tools/xtask/`, and the lint and dependency settings: `clippy.toml`, `rust-toolchain.toml` and `[workspace.lints]` in the root `Cargo.toml`. A pull request runs its own version of these, so a change to one can pass itself: a person reads it before it merges, and a green `ci-ok` alone is not enough for it.

## What merges without a person

Everything else. A pull request merges once `ci-ok` is green and an agent has reviewed it against [`REVIEW.md`](REVIEW.md) and left its record.

Agents also write most changes. [`CONTRIBUTING.md`](CONTRIBUTING.md) says what is asked of a change, whoever writes it.
