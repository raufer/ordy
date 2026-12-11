What the engine asks of the outside: a tree of files at a revision, a cache, a project's own facts, recordings, a parser and a worker.
A crate of the engine's `ports`: each trait that the application calls and an adapter of `infrastructure` implements, with its in-memory form, which stands for the outside world in tests. It holds the traits of a tree of files, of a parser, of what reads a project's file, of what reads a recording of a run and of a cache today, and one function that is no trait's, the reading of a tree through its links. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **Each trait is a folder of `src/`, and each folder holds the same files:** `port.rs` the trait, `memory.rs` its in-memory form, `error.rs` each request that cannot be answered, where the trait has one, and a file for each thing that the trait speaks in, so that a reader who knows one folder knows them all; the tree's folder holds `through.rs` beside them, the function that reads a tree's entries through its links, which no adapter does. Held by nothing yet.
- **A trait speaks the engine's words, and never a supplier's,** so that an adapter is replaced and the engine reads the same. Held by nothing yet.
- **A request that cannot be answered is an alternative of the trait's error, named for its condition,** so that a caller acts on which it was. Held by `each_refusal_says_what_happened_and_what_to_do`, for the tree's thirteen.
- **An answer that a file is encoded is held to `declared_encoding`, the form that Python publishes for a declaration,** by the in-memory form and the suite alike. Held by [`src/parser/tests/declared.rs`](src/parser/tests/declared.rs), for the form.
- **The in-memory form passes its trait's suite, as every adapter does, and holds only what the outside can hold,** so that a test on it stands for a test on an adapter. Held by [`tests/it/tree.rs`](tests/it/tree.rs), [`tests/it/parser.rs`](tests/it/parser.rs), [`tests/it/project.rs`](tests/it/project.rs), [`tests/it/recording.rs`](tests/it/recording.rs) and [`tests/it/cache.rs`](tests/it/cache.rs), and by `a_tree_in_memory_refuses_what_would_stand_beneath_a_file_a_link_or_a_nested_tree`.

## Map

<!-- begin generated map -->
- [`src/tree/`](src/tree/AGENTS.md): a tree of files at a revision, as the engine asks for one.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p ordy-ports  # the tree's types, the in-memory form held to the suite, and the reading through links held equal to the model
cargo test --doc -p ordy-ports  # the example in the documentation
```

## Pointers

- [`../ports-suite/AGENTS.md`](../ports-suite/AGENTS.md), what every adapter of a trait must do
