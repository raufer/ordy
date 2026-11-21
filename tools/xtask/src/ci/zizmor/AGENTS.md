The workflows' own lint, the stage `zizmor` of `verify`, over everything under `.github/`.

## Rules

- **The lint is given no configuration and honours no comment that ignores a finding,** so that nothing in the tree switches a finding off: every audit of its default level blocks, and a finding is mended in the workflow. It runs offline, when a file under `.github/` changed and under `--all`. A workflow that it cannot read and a report that cannot be read are a failed tool, never a clean run. Held by `tests.rs` and `../../../tests/verify/ci/hardening/zizmor.rs`, whose cases under `../../../tests/verify/cases/zizmor/` are the pinned program's own reports.
- **`.github/dependabot.yml` holds an entry for the crates, for the workflows' actions and for the Python member, each weekly, with a cooldown of seven days and one group, and none for the compiler or for the lock of perch,** so that updates come as three pull requests a week at most, none of a version younger than a week, and a person moves the toolchain and perch's four files, each in a change made for it. Held by `../../../tests/verify/ci/hardening/dependabot.rs`.
