# ordy

[![ci](https://github.com/raufer/ordy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/raufer/ordy/actions/workflows/ci.yml)

ordy makes a Python codebase's dependency graph a fact that tools and agents can ask: which imports are allowed, which tests a change owes, what the structure costs.

## What it does today

- `ordy check` judges a change in a git repository against its default branch by two rules of its own: no two source files load each other at import, and no source file imports a name that does not exist ([`docs/spec/check.md`](docs/spec/check.md)). It answers which breaches the change adds and which the base already held, and fails only on a new breach that certain imports make: one that needs an import which may not happen is reported, and passes.
- `ordy check --compat` reads a repository's import-linter contracts instead, and judges each as import-linter 2.15 judges it, save where the page states otherwise, with import-linter's verdicts and exit and a report in its form ([`docs/spec/compat.md`](docs/spec/compat.md)). It leaves out the files that git ignores, where import-linter reads every file on disk: run it before any step that writes such a file, as an install that writes `_version.py` does, or the two may differ (3.5 of that page).
- `ordy why`, `ordy reach` and `ordy dependents` prove by which chain one set of files can load another, and list what a set can load or what can load it ([`docs/spec/questions.md`](docs/spec/questions.md)).
- `ordy impact` says which tests a change can reach, with the chain of imports that says why, which files pull the most, and which changed files no test reaches ([`docs/spec/impact.md`](docs/spec/impact.md)). It narrows no run: it reads no recording of one yet, so its decision is every test.
- `ordy profile` counts what the import graph of a repository's working tree holds ([`docs/spec/profile.md`](docs/spec/profile.md)).
- `ordy describe` prints the program's own command tree.

Each command prints one JSON line, or text with `--human` ([`docs/spec/output.md`](docs/spec/output.md)).

Not built yet: rules that a repository declares itself (no configuration key is read), a run narrowed to the tests that a change owes, and a release.

## Try it

```sh
cargo install --locked --git https://github.com/raufer/ordy ordy
cd <a Python repository> && ordy profile --human
ordy check --compat --human  # where the repository holds import-linter contracts
```

## Verify a change

```sh
cargo xtask doctor  # every pinned tool against the version in use
cargo xtask verify  # judges a change: exit 0 clean, 1 findings, 2 a tool failed
```

`verify` runs the Rust toolchain that `rust-toolchain.toml` pins, and each tool at the version that `tools/xtask/Cargo.toml` pins; `doctor` names the one that is missing. A finding is one line, `[LINT-ID] path:line: what — fix: how`. [`AGENTS.md`](AGENTS.md) holds what is true of every file, and [`tools/xtask/AGENTS.md`](tools/xtask/AGENTS.md) the tool's contract. [`CONTRIBUTING.md`](CONTRIBUTING.md) says how to send a change.

## How changes are reviewed

Agents write and review most changes, each review held to [`REVIEW.md`](REVIEW.md), and a change of theirs merges on a green `ci-ok`. One maintainer approves each release and reads every pull request from outside the project before it merges; a change to the files that judge a change waits for two whole reads by agents that did not write it. [`GOVERNANCE.md`](GOVERNANCE.md) says who decides what.

## Licence

`MIT OR Apache-2.0`, at your option: [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
