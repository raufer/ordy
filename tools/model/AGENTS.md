The reference model: the plainest reading of the specification, which every fast path is tested against.
A tool, outside the rows: it depends on nothing of the workspace, and a crate or a tool depends on it in its tests alone.

## Rules

- **The pages come first:** [`graph.md`](../../docs/spec/graph.md), [`selector.md`](../../docs/spec/selector.md) and [`rules.md`](../../docs/spec/rules.md) state what the model reads, and each page's last section names the test of each statement, so that the model never answers what no page states.
- **Every answer is a set or a sorted list,** so that no answer depends on the order in which anything was given. Held by `no_answer_depends_on_order`.
- **The files of `tests/python/` are what CPython itself answered, written by the recorder and never by hand,** so that what a lookup is held to is Python's own word and no reading's: one answer is one tree, one order of its roots and one import statement of one file, and the first lines of each file say how to check one by hand. `src/recorded/` reads them. Held by `every_tree_order_and_question_of_the_grid_and_of_the_trees_made_by_hand_has_its_answer`, for a file that is cut, opened or written otherwise, or of other trees or orders; that an answer is the interpreter's is held by the check below alone, which a maintainer runs.
- **A reading under given roots differs from a recorded answer only where `BOUNDS`, in `src/recorded/bounds.rs`, names the answer with the statement that says why, and that list only shrinks,** so that each difference from Python is one that a page states. Held by `src/recorded/tests/given.rs` for the model, and by `crates/contexts/engine/domain/graph/tests/it/recorded.rs` for linking.

## Map

<!-- begin generated map -->
- [`src/laws/`](src/laws/AGENTS.md): the laws of the three pages, each a property of any `Implementation` on random graphs and rules, and the harness that runs one.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p model  # the model's tests, and every law on it and on its wrong implementations
cargo run -p model --example record -- <python> --check  # a maintainer's: records again with the interpreter at that path, and compares each file of `tests/python/` byte for byte; without `--check` it writes them
```
