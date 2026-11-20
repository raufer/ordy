# importa

importa makes a Python codebase's dependency graph a fact that tools and agents can ask: which imports are allowed, which tests a change owes, what the structure costs. Its one command so far, `importa describe`, prints the command tree as one JSON line; [`docs/spec/output.md`](docs/spec/output.md) states what every command prints.

## Verify a change

```sh
cargo xtask doctor  # every pinned tool against the version in use
cargo xtask verify  # judges a change: exit 0 clean, 1 findings, 2 a tool failed
```

`verify` runs the Rust toolchain that `rust-toolchain.toml` pins, and `cargo-nextest` and `uv` at the versions that `tools/xtask/Cargo.toml` pins; `doctor` names the one that is missing. A finding is one line, `[LINT-ID] path:line: what — fix: how`. [`AGENTS.md`](AGENTS.md) holds what is true of every file, and [`tools/AGENTS.md`](tools/AGENTS.md) the tool's contract.

## Licence

`MIT OR Apache-2.0`, at your option: [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
