The repository's own tool: `xtask` judges a change, writes the generated files and checks the pinned tools.
A member outside the rows: `xtask` depends on nothing of the workspace, and nothing depends on it.

## Rules

- **`cargo xtask verify` is the one way a change is judged,** on a laptop and in CI, so that each place gives the same verdict. Held by `xtask/tests/verify/`.
- **Exit `0` is clean, `1` findings, `2` a tool itself failed, and a finding outranks a failed tool,** so that a caller reads one number. Findings go to standard output, one a line; a failed tool's line and the notes, to standard error. Held by `xtask/tests/verify/contract.rs`.
- **A finding is one line, `[LINT-ID] path:line: what — fix: how`,** so that people, agents and tools read one shape. A tool's own code is its id (`E0425`, cargo's lint as its note names it); `--format json` and `--format github` render the same fields. Held by the tests of `xtask/src/finding.rs` and `xtask/src/render.rs`.
- **On a laptop `verify` runs what the change affects and no more, and `verify --all` is for the run that must judge everything,** so that a change is judged in seconds; CI runs the rest. A changed file affects the crate it belongs to, and every test of that crate runs, the unit tests, the integration tests and the doc tests, so that no edit passes with its own tests unrun; a file of the workspace's build affects every crate, and a file of no crate none. `--all` runs every stage over the whole workspace, the change still measured against its base. `xtask/src/affected.rs` states what a changed file affects of the crates, and each stage's file when it runs. Held by `changes.rs` and `selection.rs` of `xtask/tests/verify/`.
- **The crates that depend on a changed one are CI's,** for the reason `xtask/src/stages/mod.rs` gives.
- **A stage that did not run says so, with why, in its note,** so that a skipped stage is never taken for a passed one; a stage that ran adds what it chose and why, where it chose. `xtask/src/changed.rs` says the base, and what runs outside git.
- **A stage only decides, and `verify` alone prints and exits,** so that every stage is tested on a fake machine. `verify` rewrites no file: what it writes lives under cargo's target directory. The stages that run tests start their programs without each variable of `xtask/src/rewrite.rs`, a variable that tells a test to write its goldens again, and when one was set and tests ran, the last note says so. The tree's cargo configuration sets none of them: an entry for one under `[env]` of `.cargo/config.toml`, of `.cargo/config` or of a file that either includes is `[rewrite]`, at its line, and no test is started. Not judged: a `runner` in the tree's cargo configuration can still set such a variable, and so can a test's own code; the configuration that cargo reads outside the tree is the caller's, like the shell. Held by `rewrite.rs` of `xtask/tests/verify/` and the tests of `xtask/src/rewrite.rs` and `xtask/src/system.rs`.
- **Every stage is reached from `stages::standard`, and from nowhere else,** so that one list is what `verify` runs.
- **A stage reaches programs, files, the clock, standard input and a lock only through the one `System` value,** so that no test of the crate starts a program, touches a file or reads the time, save the tests under `xtask/tests/verify/hook/` that run the hooks' shim under `sh` and try the machine's own lock and paths, each in a folder it makes and removes, beside the one stand-in program they share. Held by the fake of `xtask/tests/verify/` and `clippy::disallowed_methods`.
- **The workspace's lints are set once, in `[workspace.lints]` of the root `Cargo.toml`, and each is denied,** so that `cargo clippy` alone gives `verify`'s verdict. Every crate inherits them: `cargo::missing_lints_inheritance` refuses a manifest with no `[lints]`.
- **A suppression is `#[expect(lint, reason = "…")]` on the item where the lint fires,** so that it is judged where it sits and fails once stale. `allow` is refused outright (`clippy::allow_attributes`).
- **A lint enters with a case that must fail,** replayed from a real run by `xtask/tests/verify/`, so that it is known to bite; `xtask/tests/verify/main.rs` states where each kind keeps its case.
- **Each tool that `verify` runs has one pin, in one home,** so that a laptop and CI run one version: the compiler's, `channel` of the root `rust-toolchain.toml`; the rest, `[package.metadata.pins]` of `xtask/Cargo.toml`. Held by `cargo xtask doctor` (`PIN-001`).
- **`cargo xtask gen` alone writes the generated files,** so that one command mends a stale one: a stale file is `[gen]`, and a change that an older client could not read `OUT-003`. `xtask/src/gen/mod.rs` holds the list of generators and a generator's contract; no stage of `verify` runs them, and a crate's own test holds its committed files. Held by `xtask/tests/verify/gen.rs`.
- **A member outside `crates/` states `publish = false`, and depends on a crate of the workspace only where `crates/map.toml` lists it,** so that a tool is never published; `xtask` is given none, so that no change to the product rebuilds the tool that judges it. Held by MAP-002.
- **A message says what happened, and its fix what to do, each in full sentences with identifiers in backticks,** so that a finding needs nothing beside it. No "please", "sorry", "illegal", "bad", "soon", "new" or "currently".
- **The map lint judges a crate by its folder and the dependencies its manifest declares, never by its source,** so that what may depend on what is a fact of the manifests. `xtask/src/map/mod.rs` states what it reads and each id, `MAP-001` to `MAP-005`, `MAP-007` and `MAP-012`. Held by `xtask/tests/verify/map.rs`.
- **A map with a fault is a `[map]` finding, and no crate is judged by it,** so that a mistyped key never passes as no key. Held by the tests of `xtask/src/map/read.rs`, and by `xtask/tests/verify/map/stage.rs` for the crates left unjudged.
- **The dependencies meet `deny.toml`, and no other file is the policy,** so that a licence, a source or a second way to a supplier's crate never enters in silence: the stage `deny` runs cargo-deny's licences, sources and bans offline, where a supplier's crate is one line of `[bans] deny`, wrapped by its one crate (`MAP-006`). It gives cargo-deny `deny.toml` by its path, and a `deny.toml` that is missing, is not TOML or is a folder is one `[deny]` finding. Held by `xtask/tests/verify/dependencies.rs` and `xtask/tests/verify/dependencies/policy.rs`, whose `the_stage_gives_cargo_deny_the_policy_by_its_path` holds the path.
- **The ledger of `upstream/` accounts for every test function of the copies, and its rows not yet covered never rise without a moved pin,** so that parity with the two libraries is never lost in silence: `UPSTREAM-001` holds each row to a test function of its copy, a covered row to a test of this repository, each copy to its pin, and both to the base of the change. `xtask/src/upstream/mod.rs` says what it holds; ast-grep reads a copy of each text under the tool's own configuration, and a file with no answer is a failed tool. Held by `xtask/tests/verify/upstream.rs` and the files of `xtask/tests/verify/upstream/`.
- **The known findings only shrink,** so that a finding let stand is seen until it is fixed: a finding in `known.toml` is not reported; a stale entry is `[known]`, and an added entry or a raised `size` is `KNOWN-001` until a commit's trailer names that entry and says why. A lint is listed only when a stage of `PRODUCERS` in `xtask/src/known/list.rs` produces it, as only its entries can be found stale; a table of any other lint is `[known]`. Held by `xtask/tests/verify/known.rs`.
- **A test removed, skipped or loosened is `TEST-016` until a commit's trailer names that test and says why,** so that coverage never falls in silence; a rename is a removal, and a `mod` line removed or put under a skip takes the tests of its file with it. `xtask/src/known/facts.rs` says what a test, an oracle and a skip are, and what a reader of syntax does not see. Held by `xtask/tests/verify/weakened.rs`.
- **ast-grep reads a copy of each text and never a file of the tree, under the tool's own configuration, and every copy given owes an answer,** so that nothing a change puts in the tree makes the reader pass over a test; a file with no answer is a failed tool. Held by `xtask/tests/verify/known/reader.rs` and the `reader-` cases.
- **A trailer names the one entry or the one test it admits, and git's own parser reads it from the commits of the change,** so that nothing is admitted by a line that only looks like one. No trailer admits a suppression in code. Held by `xtask/tests/verify/known.rs` and `weakened.rs`.

## Map

<!-- begin generated map -->
- `xtask/`: judges a change to the repository with `cargo xtask verify`, writes every generated file with `cargo xtask gen`, and checks the pinned tools with `cargo xtask doctor`.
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
- **known finding**: a finding that `known.toml` records with its reason; `verify` does not report it.
- **entry**: one row of `known.toml`: a lint, a key and a reason.
- **trailer**: a `Key: value` line in the last paragraph of a commit's message, as git reads it.
- **oracle**: what a test asserts with: an assertion, an expected panic, or its message.
- **skip**: an attribute that keeps a test from running or from being compiled, known by its text.

Reads from [`../upstream/AGENTS.md`](../upstream/AGENTS.md): copy, ledger, row, and the pin of a copy.

Translates at: each file under `xtask/src/stages/`, and `xtask/src/gen/report.rs`, where a tool's own report becomes findings; `xtask/src/map/workspace.rs`, where cargo's description of the workspace becomes its members.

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
cargo xtask hook stop --host claude  # answers a harness's hook from standard input; `xtask/src/hook/AGENTS.md`
cargo nextest run -p xtask  # this crate's tests alone
cargo nextest run -p xtask -E 'test(/^lints::/)'  # the cases of the planted faults
cargo xtask verify --all --base main  # every stage over the whole workspace, the change still measured against the commit
cargo nextest run -p xtask -E 'test(/^(map|dependencies)::/)'  # the recorded cases of the map and of the dependencies
cargo nextest run -p xtask -E 'test(/^upstream::/)'  # the upstream lint: its tests and its recorded cases
git commit -m '<subject>' -m 'Known-Finding: <LINT> "<key>" <reason>'  # admits one entry
git commit -m '<subject>' -m 'Test-Change: <path>::<test> <reason>'  # answers for one test
cargo xtask plan --stage pr --base main  # what a pull request's run is due in CI; `--stage main` for a push to `main`
cargo xtask verdict --due 'plan verify' --jobs jobs.json  # the answer of `ci-ok` for a run's list of jobs
```

## Pointers

- [`xtask/src/lib.rs`](xtask/src/lib.rs), the contract
- [`xtask/ORIGIN.md`](xtask/ORIGIN.md), where the tool began
