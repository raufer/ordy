Judges a change to the repository with `cargo xtask verify`, writes every generated file with `cargo xtask gen`, and checks the pinned tools with `cargo xtask doctor`.
A tool, outside the rows: it depends on nothing of the workspace, and nothing depends on it.

## Rules

- **`cargo xtask verify` is the one way a change is judged,** on a laptop and in CI, so that each place gives the same verdict. Held by `tests/verify/`.
- **Exit `0` is clean, `1` findings, `2` a tool itself failed, and a finding outranks a failed tool,** so that a caller reads one number. Findings go to standard output, one a line; a failed tool's line and the notes, to standard error. Held by `tests/verify/contract.rs`.
- **A finding is one line, `[LINT-ID] path:line: what — fix: how`,** so that people, agents and tools read one shape. A tool's own code is its id (`E0425`, cargo's lint as its note names it); `--format json` and `--format github` render the same fields. Held by the tests of `src/finding.rs` and `src/render.rs`.
- **On a laptop `verify` runs what the change affects and no more, and `verify --all` is for the run that must judge everything,** so that a change is judged in seconds; CI runs the rest. A changed file affects the crate it belongs to, and every test of that crate runs, the unit tests, the integration tests and the doc tests, so that no edit passes with its own tests unrun; a file of the workspace's build affects every crate, and a file of no crate none. `--all` runs every stage over the whole workspace, the change still measured against its base. `src/affected.rs` states what a changed file affects of the crates, and each stage's file when it runs. Held by `changes.rs` and `selection.rs` of `tests/verify/`.
- **The crates that depend on a changed one are CI's,** for the reason `src/stages/mod.rs` gives.
- **A stage that did not run says so, with why, in its note,** so that a skipped stage is never taken for a passed one; a stage that ran adds what it chose and why, where it chose. `src/changed.rs` says the base, and what runs outside git.
- **A stage only decides, and `verify` alone prints and exits,** so that every stage is tested on a fake machine. `verify` rewrites no file: what it writes lives under cargo's target directory. The stages that run tests start their programs without each variable of `src/rewrite.rs`, a variable that tells a test to write its goldens again, and when one was set and tests ran, the last note says so. The tree's cargo configuration sets none of them: an entry for one under `[env]` of `.cargo/config.toml`, of the file of that name with no `.toml`, or of a file that either includes is `[rewrite]`, at its line, and no test is started. Not judged: a `runner` in the tree's cargo configuration can still set such a variable, and so can a test's own code; the configuration that cargo reads outside the tree is the caller's, like the shell. Held by `rewrite.rs` of `tests/verify/` and the tests of `src/rewrite.rs` and `src/system.rs`.
- **Every stage is reached from `stages::standard`, and from nowhere else,** so that one list is what `verify` runs.
- **A stage reaches programs, files and the clock only through the one `System` value,** so that no test of the crate starts a program, touches a file or reads the time, save where `src/hook/AGENTS.md` says. Held by the fake of `tests/verify/` and `clippy::disallowed_methods`.
- **A lint enters with a case that must fail,** replayed from a real run by `tests/verify/`, so that it is known to bite; `tests/verify/main.rs` states where each kind keeps its case.
- **Each tool that `verify` runs has one pin, in one home,** so that a laptop and CI run one version: the compiler's, `channel` of the root `rust-toolchain.toml`; the rest, `[package.metadata.pins]` of this crate's `Cargo.toml`. Held by `cargo xtask doctor` (`PIN-001`).
- **`cargo xtask gen` alone writes the generated files,** so that one command mends a stale one: a stale file is `[gen]`, and a change that an older client could not read `OUT-003`. `src/gen/mod.rs` holds the list of generators and a generator's contract; no stage of `verify` runs them, and a crate's own test holds its committed files. Held by `tests/verify/gen.rs`.
- **A message says what happened, and its fix what to do, each in full sentences with identifiers in backticks,** so that a finding needs nothing beside it. No "please", "sorry", "illegal", "bad", "soon", "new" or "currently".

## Map

<!-- begin generated map -->
- [`src/changelog/`](src/changelog/AGENTS.md): holds the changelog as data: the files of `changes/`, the table of surfaces and what a change owes.
- [`src/ci/`](src/ci/AGENTS.md): what the workflow `.github/workflows/ci.yml` asks of the tool, so that each of its decisions is code with tests and no YAML.
- [`src/hook/`](src/hook/AGENTS.md): the hooks of a coding harness, as one command of the tool.
- [`src/known/`](src/known/AGENTS.md): known findings, and the two trailers: a finding that already exists may be recorded in `known.toml`, so that the list only shrinks, and a change that adds to the list, or removes, skips or loosens a test, needs a trailer that names what it admits.
- [`src/map/`](src/map/AGENTS.md): the map lint: holds every crate of the workspace to `crates/map.toml`, from what the manifests declare and never from a crate's source.
- [`src/rules/`](src/rules/AGENTS.md): holds the sizes and the names of a crate's files and folders, each crate's inheritance of the workspace's lints, and a test's time allowance.
- [`src/stages/`](src/stages/AGENTS.md): the stages that `verify` runs over this repository, and what they share: starting a tool, and telling a tool's findings from its failure.
- [`src/upstream/`](src/upstream/AGENTS.md): the upstream lint, `UPSTREAM-001`: holds the ledger of `upstream/` to the copies beside it, each copy to its pin, and both to the base of a change.
<!-- end generated map -->

## Language

Owns:

- **lint**: an invariant that a tool holds over a change, named by the id its findings carry.
- **finding**: one thing wrong with a change: a lint's id, a path and a line, what happened, and the fix.
- **tool failure**: a tool that could not do its work, which is never the change's fault.
- **stage**: one part of `verify`, a lint or a run of tests.
- **outcome**: what a stage or a run found, and which tools failed.
- **note**: a line on standard error that moves no exit code.
- **pin**: the version of a tool that `verify` runs, as its one home states it.
- **changed set**: every path that differs from the base, committed or not, and every untracked file that git does not ignore.
- **generator**: a crate's example that writes files the repository commits, one entry of `GENERATORS`.
- **generated file**: what a generator writes, never edited by hand.
- **map**: `crates/map.toml`, which says what each row, context and layer of the workspace may depend on.
- **hub**: an `AGENTS.md`, which says what its part is and what holds there.
- **part**: what a hub describes: the repository, a member, a row, a context, a layer, a crate, or a folder of a crate.
- **class**: one of the five kinds of hub, which sets its allowance and whether it carries `## Language`.
- **allowance**: the most lines and tokens that a hub of a class holds, a token being four characters.
- **chain**: what an agent reads on its way to a file: the root hub, each hub above, and the hub itself.
- **known finding**: a finding that `known.toml` records with its reason; `verify` does not report it.
- **entry**: one row of `known.toml`: a lint, a key and a reason.
- **trailer**: a `Key: value` line in the last paragraph of a commit's message, as git reads it.
- **oracle**: what a test asserts with: an assertion, an expected panic, or its message.
- **skip**: an attribute that keeps a test from running or from being compiled, known by its text.

Reads from [`../../upstream/AGENTS.md`](../../upstream/AGENTS.md): copy, ledger, row, and the pin of a copy.

Translates at: each file under `src/stages/`, and `src/gen/report.rs`, where a tool's own report becomes findings; `src/map/workspace.rs`, where cargo's description of the workspace becomes its members.

Never says: door, for `verify`; rule, for a lint; check, for a stage; debt, for a finding that is let stand; budget, for an allowance; error, for a finding; gate, for a stage.

Synonyms to avoid: problem and violation, for finding.

## Commands

```sh
cargo xtask verify  # what the change affects
cargo xtask verify --base main  # the change measured against a commit
cargo xtask verify --fast  # the lints alone
cargo xtask verify --tests  # the tests alone
cargo xtask verify --format json  # the same findings as JSON, one a line; or `github`
cargo xtask gen  # every generated file; `--check` writes none
cargo xtask doctor  # every pinned tool against the version in use
cargo nextest run -p xtask  # this crate's tests alone
cargo nextest run -p xtask -E 'test(/^lints::/)'  # the cases of the planted faults
cargo xtask verify --all --base main  # every stage over the whole workspace, the change still measured against the commit
uvx --from 'reuse[charset-normalizer]' reuse lint  # every file's licence
cargo xtask plan --stage pr --base main  # what a pull request's run is due in CI; `--stage main` for a push to `main`
cargo xtask verdict --due 'plan verify' --jobs jobs.json  # the answer of `ci-ok` for a run's list of jobs
```

## Pointers

- [`src/lib.rs`](src/lib.rs), the contract
- [`ORIGIN.md`](ORIGIN.md), where the tool began
