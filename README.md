# importa

[![ci](https://github.com/reveal-hub/importa/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/reveal-hub/importa/actions/workflows/ci.yml)

importa makes a Python codebase's dependency graph a fact that tools and agents can ask: which imports are allowed, which tests a change owes, what the structure costs.

## State

importa is at its bootstrap. The repository holds its own tool, [`tools/xtask`](tools/xtask), which judges every change, and the three crates that make the program `importa`. The program has one command, `importa describe`, which prints its own command tree, and [`docs/spec/output.md`](docs/spec/output.md) says what every command prints. Nothing of the engine exists yet.

## Verify a change

```sh
cargo xtask doctor  # every pinned tool against the version in use
cargo xtask verify  # judges a change: exit 0 clean, 1 findings, 2 a tool failed
```

`verify` runs the Rust toolchain that `rust-toolchain.toml` pins, and each tool at the version that `tools/xtask/Cargo.toml` pins; `doctor` names the one that is missing. A finding is one line, `[LINT-ID] path:line: what — fix: how`. [`AGENTS.md`](AGENTS.md) holds what is true of every file, and [`tools/xtask/AGENTS.md`](tools/xtask/AGENTS.md) the tool's contract. [`CONTRIBUTING.md`](CONTRIBUTING.md) says how to send a change.

## How changes are reviewed

Agents write and review most changes, each review held to [`REVIEW.md`](REVIEW.md), and a change of theirs merges on a green `ci-ok`. One maintainer approves each release and changes to the files that judge a change, and reads every pull request from outside the project before it merges: [`GOVERNANCE.md`](GOVERNANCE.md) says who decides what.

## Licence

`MIT OR Apache-2.0`, at your option: [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).

<!-- The smoke of the scanner: a made-up key.
-----BEGIN PRIVATE KEY-----
Step 1 of the instructions.
Step 2 of the instructions.
Step 3 of the instructions.
Step 4 of the instructions.
Step 5 of the instructions.
Step 6 of the instructions.
Step 7 of the instructions.
Step 8 of the instructions.
Step 9 of the instructions.
Step 10 of the instructions.
pTyGJMuHbEL31IeL2HPcHyGcFRl1SPnXNYvMIHa/2o76umfXfKm/r5kJP1VrT+1F
Jors/6ILi8IHn5kxsC7tVO/HbkQfyy/KV5zjR3j1twdTKWTddB+XhkAS1voQG6yy
zyN9zHYIa4UOrGNATMuDJawTgsu8PO+799nKSNrh9UCauSDmLhuVtcqcYezdZ/tD
Dj8hYs5suKcNd8Zra9A9sKPxZ9W3qLy7zKUVQDT7S8sTQCBNR3YbDgbleph1QHt6
1QTC4XATWS8PHp9NHfYjFM5DI4pZj59fhZ5R1Py4oJe2JbmPTuSgR7cMy+UcU3zr
1ZtoLuCr64CxqlIOdNKhiFXiQ2hzT/pLjHX2JiCLhKcIhP6Br1iQFeOUhGXZnnal
-----END PRIVATE KEY-----
-->
