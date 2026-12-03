# ordy

[![ci](https://github.com/raufer/ordy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/raufer/ordy/actions/workflows/ci.yml)

ordy makes a Python codebase's dependency graph a fact that tools and agents can ask: which imports are allowed, which tests a change owes, what the structure costs.

## State

ordy is at its bootstrap. The repository holds its own tool, [`tools/xtask`](tools/xtask), which judges every change, and the crates that make the program `ordy`. The program has five commands: `ordy describe`, which prints its own command tree; `ordy profile`, which counts what the import graph of a repository's working tree holds; and `ordy why`, `ordy reach` and `ordy dependents`, which prove by which chain one set of files can load another, and list what a set can load or what can load it ([`docs/spec/questions.md`](docs/spec/questions.md)). [`docs/spec/output.md`](docs/spec/output.md) says what every command prints. The engine builds the graph; it judges no rule yet.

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
