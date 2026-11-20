The command tree: its leaves, the reading of a line, and the rendering for a person. It returns the output, and never prints.
A crate of the row `faces`. It depends on `formats` alone of the workspace; its words are the `### cli` block of [`../AGENTS.md`](../AGENTS.md).

## Rules

- **A leaf is one entry of `tree()`, in `src/answer/leaves.rs`, and one folder of `src/`,** with the same roles in each: `leaf.rs` for what it declares, `args.rs` for how its words become arguments, `run.rs` for what it returns, `tests.rs`. So that the census reads every leaf from one list, and a leaf is found by its name.
- **A leaf states a line that provokes each reason it lists, and lists every reason that such a line can meet** (`Command::refusing`), so that no refusal is declared and never seen. Held by `tests/it/census.rs`, each of whose checks must find the leaf of `tests/it/reach.rs`, made wrong one way at a time in `tests/it/planted.rs`.
- **`answer` is the one way in:** it reads the line, runs the leaf and returns an `Answered`: the output, the text to write, the stream and the exit status. A leaf returns its outcome with the `args` it was given.
- **The folders depend in one direction: `tree`, then `line` and `describe`, then `answer`; `human` reads `formats` alone,** so that no two folders need each other.
- **A golden is written by one test alone, `every_answer_is_its_golden_in_both_forms`, when it runs with `GOLDENS=overwrite` set,** after its change has been read; it is never edited by hand. `cargo xtask verify` never writes one: it starts the tests without `GOLDENS`, whatever the environment holds. The page's two example lines are goldens, held by `tests/it/goldens.rs`.
- **The census's validator, `jsonschema`, is a test's dependency alone, pinned exactly,** so that no program ships it.

## Commands

```sh
cargo nextest run -p importa-cli  # the unit tests, the census and the goldens
cargo nextest run -p importa-cli -E 'binary(it)'  # the census and the goldens alone
GOLDENS=overwrite cargo nextest run -p importa-cli -E 'test(every_answer_is_its_golden_in_both_forms)'  # writes the goldens again
```

## Pointers

- [`tests/it/census.rs`](tests/it/census.rs), each check of the census; [`tests/it/planted.rs`](tests/it/planted.rs), the leaves it must find
- [`tests/it/goldens/`](tests/it/goldens/json/tree.json), the goldens, a folder for each form
