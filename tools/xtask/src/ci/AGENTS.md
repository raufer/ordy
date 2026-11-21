What the workflows under `.github/workflows/` ask of the tool, so that each of their decisions is code with tests and no YAML.

## Rules

- **`ci-ok` answers from the run's own list of jobs,** so that a job that did not run is never read as one that passed: a job that is due and failed, timed out, was cancelled, was skipped or is missing is red, and so is a run with no plan. Held by `../../tests/verify/ci/verdict.rs`.
- **A test that the runner runs at the base is run in the change, or a `Test-Change` trailer names it (`TEST-016`),** so that no test goes unseen where Rust does not look: `listed.rs` compares the runner's own lists, a test being its binary and full name. The runner lists no Python test and no doc test, so neither is compared. Held by `listed/tests.rs` and `../../tests/verify/ci/listed.rs`.
- **A tool that CI must install is a row of `[package.metadata.archives]` in `../../Cargo.toml`, beside its pin and its arm of `Pinned::source` in `../doctor.rs`,** so that no step installs a tool by name; `scan` takes its scanner from the base's row. Held by `archives::judge` (`PIN-001`), which `doctor` runs, `archives/tests.rs` and `../../tests/verify/ci/archives.rs`.

## Map

<!-- begin generated map -->
- [`drift/`](drift/AGENTS.md): the rules that GitHub holds for `main`, held to what the repository expects: `cargo xtask drift`.
- [`plan/`](plan/AGENTS.md): what a run of the workflow is due: `cargo xtask plan --stage pr|main`.
- [`scanned/`](scanned/AGENTS.md): where the secret scanner's findings stand in the commits that a run judges: `cargo xtask scanned`.
- [`shape/`](shape/AGENTS.md): the structure that the workflow keeps so that the answer of `ci-ok` can be relied on, judged on the workflow's parsed document.
- [`zizmor/`](zizmor/AGENTS.md): the workflows' own lint, the stage `zizmor` of `verify`, over everything under `.github/`.
<!-- end generated map -->

## Commands

```sh
cargo xtask plan --stage pr --base main  # what a pull request's run is due in CI; `--stage main` for a push to `main`
cargo xtask listed --base main --base-tree DIR --before FILE --after FILE  # in CI: the runner's two lists of tests, compared
cargo xtask verdict --due 'plan verify' --jobs jobs.json  # the answer of `ci-ok` for a run's list of jobs
cargo nextest run -p xtask -E 'test(/ci::/)'  # all of the above, held
```
