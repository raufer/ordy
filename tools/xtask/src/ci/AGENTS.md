What the workflow `.github/workflows/ci.yml` asks of the tool, so that each of its decisions is code with tests and no YAML.

## Rules

- **`ci-ok` answers from the run's own list of jobs,** so that a job that did not run is never read as one that passed: a job that is due and failed, timed out, was cancelled, was skipped or is missing is red, and so is a run with no plan. Held by `../../tests/verify/ci/verdict.rs`.
- **A job of the workflow is a row of `JOBS` in `plan.rs`, with when a run is due it,** so that `ci-ok` names every job a plan can owe. The plan fails closed; a pull request's plan is what its planner and the base's name, and a base that does not answer leaves none. Held by `plan/tests.rs` and `../../tests/verify/ci/plan.rs`.
- **A test that the runner runs at the base is run in the change, or a `Test-Change` trailer names it (`TEST-016`),** so that no test goes unseen where Rust does not look: `listed.rs` compares the runner's own lists, a test being its binary and full name. Held by `listed/tests.rs` and `../../tests/verify/ci/listed.rs`.
- **The committed workflow is held whole, by equality with `../../tests/verify/ci/table.rs` and `../../tests/verify/ci/scripts.rs`, and is the one file of its folder,** so that a line changed in the workflow is a line changed there. A change that edits both is held by its reader alone, since a pull request runs its own workflow and tests. Held by `../../tests/verify/ci/workflow.rs`.
- **The workflow's structure is judged on its parsed document, never on its lines,** so that a quoted key or a step that is switched off is seen; `shape.rs` states what it keeps. Held by the tests beside `../../tests/verify/ci/shape.rs`.
- **A tool that CI must install is a row of `[package.metadata.archives]` in `../../Cargo.toml`, beside its pin and its arm of `Pinned::source` in `../doctor.rs`,** so that the workflow names no tool. Held by `archives::judge` (`PIN-001`), which `doctor` runs, and `../../tests/verify/ci/archives.rs`.

## Commands

```sh
cargo xtask plan --stage pr --base origin/main  # a pull request's plan
cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE  # the runner's two lists, compared
cargo xtask verdict --due "plan verify" --jobs jobs.json  # the answer of `ci-ok`
cargo nextest run -p xtask -E 'test(/ci::/)'  # all of it, held
```
