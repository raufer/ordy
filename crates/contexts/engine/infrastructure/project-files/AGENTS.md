A project's own facts, read from its packaging files: its roots and its external packages.
An adapter of the engine's `infrastructure`, and the one crate that depends on the reader of TOML. Of what its line names, it holds today what a project's `pyproject.toml` states of its roots: `ProjectFiles`, which implements the trait `Projects` of `ports`. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **A project's file is read by its build backend's keys as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) 1.23 to 1.31 state them, and held equal to the reference model's reading,** so that the page, the model and the engine read one file alike. Held by [`tests/it/model.rs`](tests/it/model.rs), on every file that a set of backends, keys, values and paths makes, and by [`tests/it/one_key.rs`](tests/it/one_key.rs), on the files of one key, a test for each backend.
- **A file that cannot be read says why, in words that name its bytes, its TOML, the key of another kind or the folder,** so that the answer that refuses the codebase tells what to mend. Held by `a_file_that_cannot_be_read_says_why`, in [`src/tests.rs`](src/tests.rs).
- **It reads the bytes that it is given and nothing else: no file, variable or program,** so that a reading is the same wherever it runs. Held by [`tests/it/suite.rs`](tests/it/suite.rs), the suite of the reader.

## Commands

```sh
cargo nextest run -p ordy-project-files  # the reading, held to the suite and to the model
```

## Pointers

- [`../../ports/ports/AGENTS.md`](../../ports/ports/AGENTS.md), the trait that it implements
