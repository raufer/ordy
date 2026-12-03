The command tree: its leaves, the reading of a command line, and the rendering for a person. It returns the output, and never prints.
A crate of the row `faces`. It depends on `formats`, `run`, `spelling` and `written` alone of the workspace; its words are the `### cli` block of [`../AGENTS.md`](../AGENTS.md).

## Rules

- **A leaf is one item of `tree()`, in `src/answer/leaves.rs`, and one folder of `src/`,** with the same roles in each: `leaf.rs` for what it declares, `args.rs` for how its words become arguments, `run.rs` for what it returns, `tests.rs`. The three leaves that ask a question, `why`, `reach` and `dependents`, each keep their `leaf.rs` and share the other roles, and `next.rs` for their next actions, in `src/question/`. So that the census reads every leaf from one list, and a leaf is found by its name.
- **A leaf's own options each take one value, the word after it or the text after `=`, and are read by `line` from what each command `takes`,** so that one reader knows every option of the tree, and an option of another leaf is refused as unknown. Held by `src/question/tests.rs`.
- **A leaf states a command line that provokes each reason it lists, and lists every reason that such a command line can meet** (`Command::refusing`), so that no refusal is declared and never seen. Held by `tests/it/census.rs`, each of whose checks must find the leaf of `tests/it/sample.rs`, made wrong one way at a time in `tests/it/planted.rs`.
- **`answer` is the one way in:** it reads the command line, runs the leaf and returns an `Answered`: the output, the text to write, the stream and the exit status. A leaf returns its outcome with the `args` it was given.
- **The folders depend in one direction: `tree`, then `line`, `describe`, `profile` and `question`, then `why`, `reach` and `dependents`, then `answer`; `human` reads `formats` alone,** so that no two folders need each other.
- **A golden is written by one test alone, and never by hand or by `cargo xtask verify`:** [`cases-and-goldens.md`](../../../.agents/skills/writing-tests/references/cases-and-goldens.md) states how, and what holds it.
- **The census answers each stated line over a stand-in; the host answers each again over the engine that the program composes,** so that an example or a refusing line that only the stand-in can answer fails a test. Held by [`../../hosts/ordy/tests/it/lines.rs`](../../hosts/ordy/tests/it/lines.rs), on a tree that `git` made.
- **The census's validator, `jsonschema`, is a test's dependency alone, pinned exactly,** so that no program ships it.

## Commands

```sh
cargo nextest run -p ordy-cli  # the unit tests, the census and the goldens
cargo nextest run -p ordy-cli -E 'binary(it)'  # the census and the goldens alone
GOLDENS=overwrite cargo nextest run -p ordy-cli -E 'test(/golden_in_both_forms/)'  # writes the goldens again
```

## Pointers

- [`tests/it/census.rs`](tests/it/census.rs), each check of the census; [`tests/it/planted.rs`](tests/it/planted.rs), the leaves it must find
- [`tests/it/goldens/`](tests/it/goldens/json/tree.json), the goldens, a folder for each form
