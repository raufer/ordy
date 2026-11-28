A project's own facts, read from its packaging files: its roots and its external packages.
An adapter of the engine's `infrastructure`, and the one crate that depends on the reader of TOML. Of what its line names, it holds today what a project's `pyproject.toml` states of its roots: `ProjectFiles`, which implements the trait `Projects` of `ports`. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **A project's file is read by its build backend's keys as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) 1.23 to 1.31 state them, and held equal to the reference model's reading,** so that the page, the model and the engine read one file alike. Held by [`tests/it/model.rs`](tests/it/model.rs), on every file that a set of backends, keys, values and paths makes, and by [`tests/it/one_key.rs`](tests/it/one_key.rs), on the files of one key, a test for each backend.
- **A reading says what a file states, each root with the path judged for it, and never whether the codebase holds a file there,** so that each stated root is judged once, by the graph (1.32): hatchling's `packages` state the folder above every package named, with the package as the path judged, every other key a root judged by itself, and of the tree a reading asks only what says what the file states, setuptools' own two files beside the project's, as a file or as a link, and where flit-core's module stands. Held by `a_package_of_hatchling_states_the_folder_above_it_whatever_it_holds` and `setuptools_own_files_beside_a_project_s_file_change_its_reading_alone`, in [`src/tests.rs`](src/tests.rs).
- **What a build backend's keys and files mean is said in [`src/layout/`](src/layout/mod.rs) alone:** `backend.rs` names each backend, with the one key of a backend that names one folder, and `setuptools.rs`, `hatchling.rs`, `flit.rs` and `poetry.rs` hold a backend's reading each, so that a backend is added, or read otherwise, in one place. Held by nothing yet.
- **An invalid file says why, in words that name its bytes, its TOML, the key of another kind or the folder, and a form not read which thing makes it so,** so that the profile that names its project passed over tells what to mend. Held by `an_invalid_file_says_why`, in [`src/tests.rs`](src/tests.rs), and `src/tests/form.rs`.
- **It reads the bytes that it is given and nothing else: no file, variable or program,** so that a reading is the same wherever it runs. Held by [`tests/it/suite.rs`](tests/it/suite.rs), the suite of the reader.

## Commands

```sh
cargo nextest run -p ordy-project-files  # the reading, held to the suite and to the model
```

## Pointers

- [`../../ports/ports/AGENTS.md`](../../ports/ports/AGENTS.md), the trait that it implements
