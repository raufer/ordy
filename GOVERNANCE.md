# Governance

importa has one maintainer today. This file says who decides what, so that you know how a change is reviewed here before you send one.

## What the maintainer approves

- **Each release.**
- **The versioning of the published formats:** what a version number promises, and when a format's own version changes. [`docs/versioning.md`](docs/versioning.md) states the policy.
- **Every change to the files that judge a change:** the workflows under `.github/workflows/`, the tool in `tools/xtask/`, whose manifest holds the table of the archives that CI installs its tools from, the hooks' shim under `.claude/hooks/` and their table `.claude/settings.json`, the map `crates/map.toml`, the dependencies' policy `deny.toml`, and the lint, build and dependency settings (`clippy.toml`, `rust-toolchain.toml`, `.cargo/config.toml` and `[workspace.lints]` in the root `Cargo.toml`). So are the rules that a model is asked of a change, with their labelled cases (`perch.yaml` and `.perch/rules/`). A pull request runs its own version of these, so a change to one can pass itself: a person reads it before it merges, and a green `ci-ok` alone is not enough for it. Until the tool is complete, a change to `tools/xtask/` merges as any other does, since those changes are what build it; a change to a workflow already waits for the maintainer.

## What merges without a person

Everything else that the project's own agents wrote and reviewed. Such a change merges once `ci-ok` is green and its review, held to [`REVIEW.md`](REVIEW.md), has left its record. A pull request from anyone else is read by the maintainer before it merges.

`ci-ok` has no bypass. When it cannot pass for a reason that no pull request can mend (the service does not report it, or the check itself cannot run), the maintainer alone merges the mend, by switching the rule that requires the check off in the organisation's declaration of this repository's rules for that one merge and on again after it; the pull request says that it was merged so and why, and the next run on `main` must be green.

Agents write most changes. [`CONTRIBUTING.md`](CONTRIBUTING.md) says what is asked of a change, whoever writes it.
