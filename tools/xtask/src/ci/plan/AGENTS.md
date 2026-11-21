What a run of the workflow is due: `cargo xtask plan --stage pr|main`.

## Rules

- **A job of the workflow is a row of `JOBS` in `../plan.rs`, with when a run is due it,** so that `ci-ok` names every job a plan can owe. The plan fails closed: a job that watches paths is due as well when the change cannot be read, is empty, or holds a path of `PLANNERS`. Held by `tests.rs` and `../../../tests/verify/ci/plan.rs`.
- **A pull request's plan is what its planner and the base's name, and a planner reads the paths of the change from git and nothing of the workspace,** so that a pull request can widen the plan and never narrow it, and nothing that a change holds can silence the planner of its base, which is asked from the base's own tree. Held by `tests.rs` and `../../../tests/verify/ci/plan.rs`.
- **A base that gives no plan owes every job that the table names, and the run says so in its summary,** since a silent base is then the base's own fault or the runner's, and the pull request that mends it must be able to pass on its own merits. While the base cannot be asked, nothing holds that a change drops no job, except that dropping one edits the workflow and its table in the same change, which is read before it merges. Held by `../../../tests/verify/ci/unasked.rs`.
