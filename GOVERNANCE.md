# Governance

importa has one maintainer today. This file says who decides what, so that you know how a change is reviewed here before you send one.

## What the maintainer approves

- **Each release.**
- **The versioning of the published formats:** what a version number promises, and when a format's own version changes. [`docs/versioning.md`](docs/versioning.md) states the policy.
- **Every change to the files that judge a change:** the workflows under `.github/workflows/`, the tool in `tools/xtask/`, whose manifest holds the table of the archives that CI installs its tools from, the hooks' shim under `.claude/hooks/` and their table `.claude/settings.json`, the map `crates/map.toml`, the dependencies' policy `deny.toml`, the lint, build and dependency settings (`clippy.toml`, `rust-toolchain.toml`, `.cargo/config.toml` and `[workspace.lints]` in the root `Cargo.toml`), and the rules that a model is asked of a change, with their labelled cases (`perch.yaml` and `.perch/rules/`). So are each settings file wherever its program reads it, a pattern that opens with two stars and a slash being that name in any folder: the Rust programs' (`**/clippy.toml`, `**/.clippy.toml`, `**/rustfmt.toml`, `**/.rustfmt.toml`, `**/rust-toolchain.toml`, `**/rust-toolchain`, `**/.cargo/config.toml` and `**/.cargo/config`), the Python member's, with `python/pyproject.toml` whole (`**/pyproject.toml`, `**/ruff.toml`, `**/.ruff.toml`, `**/pyrightconfig.json`, `**/pytest.toml`, `**/.pytest.toml`, `**/pytest.ini`, `**/.pytest.ini`, `**/tox.ini`, `**/setup.cfg` and `**/.importlinter`), the test runner's (`.config/nextest.toml` and `tools/xtask/nextest.toml`) and the coding harness's (`**/.claude/settings.json`, `**/.claude/settings.local.json` and `**/.mcp.json`); the expectation of the rules of the main branch (`.github/rules.toml`), the file of code owners by its name in any folder, which takes in each place that GitHub reads one (`**/CODEOWNERS`), and this page (`GOVERNANCE.md`). A pull request runs its own version of these, so a change to one can pass itself: a person reads it before it merges, and a green `ci-ok` alone is not enough for it. Until the tool is complete, a change to `tools/xtask/` merges as any other does, since those changes are what build it, save the test runner's settings that it holds; a change to a workflow already waits for the maintainer. The file of code owners, [`.github/CODEOWNERS`](.github/CODEOWNERS), names the maintainer on a line for each of these that waits for the maintainer, and `cargo xtask land` lands a change to one only once the maintainer has approved its head.

## What merges without a person

Everything else that the project's own agents wrote and reviewed. Such a change merges once `ci-ok` is green and its review, held to [`REVIEW.md`](REVIEW.md), has left its record. A pull request from anyone else is read by the maintainer before it merges.

`ci-ok` has no bypass. When it cannot pass for a reason that no pull request can mend (the service does not report it, or the check itself cannot run), the maintainer alone merges the mend, by switching the rule that requires the check off in the organisation's declaration of this repository's rules for that one merge and on again after it; the pull request says that it was merged so and why, and the next run on `main` must be green.

Agents write most changes. [`CONTRIBUTING.md`](CONTRIBUTING.md) says what is asked of a change, whoever writes it.

## What is switched on when the repository is public

The repository is private while it is built. On the day it is made public, each of these is switched on, by the one named:

- **GitHub's own secret scanning, with push protection:** the maintainer, as a setting of the repository. The job `scan` of the workflow looks for a secret in every change before that day and after it.
- **Private reporting of vulnerabilities,** which [`SECURITY.md`](SECURITY.md) sends a reporter to: the maintainer, as a setting of the repository.
- **The code owners' review:** the rule that asks it is declared with the other rules for `main`, and asks the maintainer, whom `.github/CODEOWNERS` names.
- **The reviewers of the `release` environment:** the maintainer, who is its one reviewer, as a setting of the repository.
- **Attestations of what a release builds:** a pull request to the release workflow, which the maintainer approves as every change to a workflow.
- **Code scanning, for Rust, Python and the workflows:** the maintainer, as a setting of the repository.
- **The Scorecard:** a pull request that adds its workflow, which the maintainer approves.
- **macOS and Windows in what a pull request owes:** a pull request that adds their jobs to the workflow and to the plan's table, which the maintainer approves. Until it merges, a change is judged on Linux alone.
