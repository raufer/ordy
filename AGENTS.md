importa makes a Python codebase's dependency graph a fact that tools and agents can ask: which imports are allowed, which tests a change owes, what the structure costs.
This is the root hub. Read it first; the hub nearest the file you change adds to it.

## Rules

- **Every file states its licence:** an SPDX line where a file can carry a comment, `REUSE.toml` for the rest; all `MIT OR Apache-2.0`, save the copies under `upstream/`, which keep their projects' own; so that the licence travels with each file. Held by the stage `reuse`.
- **Cite only what is in this repository.** Code, hubs and pull requests cite the repository's own files, so that every citation resolves.
- **A suppression names its lint and its reason, in place:** `#[expect(lint, reason = "…")]`, so that it is judged where it sits and fails once stale; a finding let stand is a row of `known.toml`, a list that only shrinks. Held by `allow_attributes`, `allow_attributes_without_reason`, `unfulfilled_lint_expectations`, KNOWN-001 and `[known]`.
- **A closed sum is matched in full, with no wildcard arm,** so that a case added later fails where it is not handled. Held by `wildcard_enum_match_arm` and `match_wildcard_for_single_variants`.
- **No panic that input can reach, and no `unsafe`,** so that a failure is a value its caller sees. `unsafe_code` is denied, and `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` are denied outside tests.
- **No answer depends on order:** a hash container is never iterated, so that two runs give the same bytes. Held by `iter_over_hash_type`.
- **A function holds at most 80 lines, a Rust file 500 and a folder 15 Rust files,** so that each is read in one sitting. Held by `too_many_lines`, `STRUCT-001` and `STRUCT-006`.
- **Every public item is documented, and nothing is `pub` that its crate does not publish,** so that a crate's surface is what its docs show. Held by `missing_docs` and `unreachable_pub`.
- **A unit test does no input or output and is deterministic:** the clock is a parameter and nothing sleeps, so that a failure repeats. Held by `disallowed_methods`, whose list is in `clippy.toml`.
- **No test is removed, skipped or loosened without a trailer, and every test asserts something,** so that coverage never falls in silence. TEST-016 holds the first, as far as a reader of syntax sees: `tools/xtask/src/known/facts.rs` says what it reads, and what it does not.
- **Nothing prints but the one output** (OUT-001), so that output parses. Held by `print_stdout`, `print_stderr`, `dbg_macro`, `exit` and `disallowed_methods`.
- **Hubs are `AGENTS.md` files, and no `CLAUDE.md` sits beside one,** because Claude Code then stops reading the hub beside it.
- **A hub keeps its order and its allowance:** a header, then `## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers`, each left out when it does not apply. No notes, no history, no dates. This file holds 100 lines and 1,200 tokens at most.
- **Change this file in the change that adds or drops a member, or an invariant that is true of every file.**
- **Dependencies run in one direction:** a crate depends only on what `crates/map.toml` gives its row and its layer, and a supplier's crate enters through one crate, so that a crate's folder says what it may know. Held by the stages `map` (`MAP-001` to `MAP-005`, `MAP-007`, `MAP-012`) and `deny` (`MAP-006`).
- **Load the skill before you plan or write:** `architecture` to place code, `writing-tests` for a test, `coding-style` for Rust; so that a change starts from the rules as written, never from memory. The card `.claude/rules/skills.md` gives an agent this rule.
- **Every crate, every folder between a crate and the top, and every member has a hub, and what a hub names resolves,** so that an agent reading down from the root meets true rules where it works. Held by the stage `guides`: GUIDE-001 for what a hub names, GUIDE-002 for its allowance, GUIDE-003 for its form and its generated lines.

## Map

<!-- begin generated map -->
- [`crates/`](crates/AGENTS.md): the Rust workspace: every crate of the product, in the folder of its row.
- [`docs/`](docs/AGENTS.md): the one copy of the public prose: the specification.
- [`python/`](python/AGENTS.md): the Python member: the typed package `importa`, a project of its own.
- [`tools/`](tools/AGENTS.md): the repository's own tool: `xtask` judges a change, writes the generated files and checks the pinned tools.
- [`upstream/`](upstream/AGENTS.md): the published tests of grimp and import-linter at a pinned commit, and the ledger that accounts for each of their test functions.
<!-- end generated map -->

## Commands

```sh
cargo xtask verify  # judges a change: exit 0 clean, 1 findings, 2 a tool failed
cargo xtask gen  # writes every generated file; `--check` names a stale one
cargo xtask doctor  # every pinned tool against the version in use
cargo run -q -p importa -- describe  # the program: its command tree, as one JSON line
uvx --from 'reuse[charset-normalizer]' reuse lint  # every file's licence
```

## Pointers

- [The tool's contract](tools/xtask/AGENTS.md)
- [What the project is, and how to run `verify`](README.md)
- [What a review reports](REVIEW.md)
- [How to send a change](CONTRIBUTING.md)
- [What every command prints](docs/spec/output.md)
- [The upstream tests and their ledger](upstream/AGENTS.md)
- [Where code goes](.agents/skills/architecture/SKILL.md)
- [How a test is written](.agents/skills/writing-tests/SKILL.md)
- [How code is written](.agents/skills/coding-style/SKILL.md)
