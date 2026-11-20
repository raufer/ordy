What the workflow `.github/workflows/ci.yml` asks of the tool: the plan of a run, the verdict of `ci-ok`, the workflow's structure, and the table that CI installs the pinned tools from.

## Rules

- **`ci-ok` answers from the run's own list of jobs,** so that a job that did not run is never read as one that passed: a job that is due and failed, timed out, was cancelled, was skipped or is missing is red, and so is a run with no plan. Held by `../../tests/verify/ci/verdict.rs`.
- **A job of the workflow is a row of `JOBS` in `plan.rs`, with when a run is due it,** so that `ci-ok` names every job a plan can owe. The plan fails closed, and a pull request's plan is what its planner and the planner of the base name. Held by `plan/tests.rs` and `../../tests/verify/ci/plan.rs`.
- **The workflow's structure is judged on its parsed document, never on its lines,** so that a quoted key or a step that is switched off is seen; `shape.rs` states what it keeps. The parser is the tests' alone. Held by `../../tests/verify/ci/shape.rs`.
- **A tool that CI must install is a row of `[package.metadata.archives]` in `../../Cargo.toml`, beside its pin, and no edit of the workflow,** so that the workflow names no tool. Held by `../../tests/verify/ci/archives.rs`.
- **A row states the release's `version`, the archive's `address` with that version in it, its `sha256`, its `kind` and the `programs` to take out of it,** so that the workflow's one loop installs it; the version is the tool's pin, the checksum is the one that the release's own digest gives, and the kind is `tar.gz` or `zip`. Held by `archives::judge` (`PIN-001`) and `archives/tests.rs`.
- **`Pinned::source` in `../doctor.rs` says how CI comes by each pinned tool,** so that a tool added to `Pinned` is given a row, or the reason it has none.

## Commands

```sh
cargo xtask plan --stage main  # what a push to `main` is due
cargo xtask plan --stage pr --base origin/main  # what this planner says a pull request is due
cargo xtask verdict --due "plan verify" --jobs jobs.json  # the answer of `ci-ok` for a run's list of jobs
cargo nextest run -p xtask -E 'test(/ci::/)'  # the plan, the verdict, the structure and the table, held
```
