What every adapter of a port must do.
A crate of the engine's `ports` that only tests depend on: for each trait of `ports`, what a test says that the tree it prepared holds, and the checks that every adapter of the trait passes, the in-memory form among them.

## Rules

- **A check is a function named `assert_…` that panics where an adapter fails it, and its doc lists what it checks,** so that a test that calls it lists those outcomes as its own, as [`form.md`](../../../../../.agents/skills/writing-tests/references/form.md) asks. Held by nothing yet.
- **A check enters with a lie for each thing that it asserts:** a tree, a history, a parser, a reader of projects' files or a cache in memory that lies in that one way must fail the check by the check's own words, and one that does not lie passes every check, so that an adapter that passes is known to be held. Held by the tests of [`src/tree/tests/`](src/tree/tests/mod.rs), [`src/parser/tests.rs`](src/parser/tests.rs), [`src/project/tests.rs`](src/project/tests.rs) and [`src/cache/tests.rs`](src/cache/tests.rs), for the checks that stand; nothing yet holds that a later check brings its lies.
- **Every adapter is given the same two trees,** `Prepared::base` and `Prepared::head`, with the one answer to what changed between them, and a third for the check of its links alone, `Prepared::linked`, with its reading written out by hand; the docs of the three say what each holds for which check. Held by nothing yet.
- **The check of a tree's links cannot hold an adapter to a target that no link on a disk holds,** one with a NUL byte and an empty one, since the prepared tree stands on a disk as links: the in-memory form is held to both by its own test, and so is the adapter of a checkout that holds links as plain files, which holds both. Held by `the_in_memory_form_gives_a_target_that_no_link_on_a_disk_holds_as_it_was_put`, `a_plain_file_s_link_keeps_a_nul_byte_and_an_empty_target`.
- **What prepares a disk starts no program and knows no supplier:** `Folder`, `on_disk`, `write` and `add` make a folder's files and links, and a nested tree is made by the adapter's own test, which hands over what makes a folder another tree. Held by nothing yet.
- **Only tests depend on this crate.** Held by MAP-012.

## Commands

```sh
cargo nextest run -p ordy-ports-suite  # the suite's own proof: each lie, and the control
```

## Pointers

- [`src/tree/mod.rs`](src/tree/mod.rs), the files of a tree's checks and what each holds
- [`src/parser/checks.rs`](src/parser/checks.rs), the one check of a parser
- [`src/project/checks.rs`](src/project/checks.rs), the one check of a reader of projects' files
- [`src/cache/mod.rs`](src/cache/mod.rs), the checks of a cache: of every cache, and of one on a disk
- [`../ports/AGENTS.md`](../ports/AGENTS.md), the traits and their words
