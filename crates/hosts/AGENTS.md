The programs: each composes, and holds no logic.
The row `hosts`, at the top: a host may depend on every row below it, and nothing depends on a host. A host is what somebody runs or loads: a program, or the extension module that Python loads.

## Rules

- **A host composes and holds no logic,** so that every behaviour is tested in the crate that owns it: it hands what its caller gave, the process's command line and variables or Python's values, to the crates below, and returns what they return.
- **Only a program reads the process's arguments and variables, and a host passes each down as a value,** so that a test of a crate below gives its own. The product's other programs, the generator [`../formats/examples/schemas.rs`](../formats/examples/schemas.rs) and the benchmark of `importa-parse-ruff`, each read their own command line.
- **A host's `main` is the one place of the product that writes to standard output and standard error** (OUT-001): the text that the face returns, to the stream that the face names, and one note, with exit `1`, when the system refuses that write. A stream that was closed, or that cannot be written to, when the program started is not detected. Held by `disallowed_methods`, lifted there with its reason; the generator's `main` and the benchmark's lift it the same way, each for its report.
- **A host's tests meet it as its caller does, and test nothing that a crate below already holds:** a program's run the built program, its two streams and its exit status; the extension module's are the Python tests, on the wheel that holds it.

## Map

<!-- begin generated map -->
- [`importa/`](importa/AGENTS.md): the program `importa`: it composes the command tree with the process's command line and variables, writes the one output, and holds no logic.
- [`pymodule/`](pymodule/AGENTS.md): the extension module that the Python package loads: it composes what Python may call, and holds no logic.
<!-- end generated map -->

## Commands

```sh
cargo build -p importa  # the program, at <target>/debug/importa
cargo run -q -p importa -- describe  # the command tree, as one line
cargo nextest run -p importa  # the process: its streams and its exit status
```

## Pointers

- [`../faces/AGENTS.md`](../faces/AGENTS.md), what the program composes
- [`docs/spec/output.md`](../../docs/spec/output.md), what it prints
