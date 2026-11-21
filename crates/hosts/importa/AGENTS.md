The program `importa`: it composes the command tree with the process's command line and variables, writes the one output, and holds no logic.
A crate of the row `hosts`. It depends on `cli` alone of the workspace, and in its tests on `formats`.

## Rules

- **`src/main.rs` calls `cli::answer` with the tree of `cli::tree`, the words after the program's name, the value of `IMPORTA_OUTPUT` and its own version, and nothing else,** so that the program is the command tree and holds no rule of its own: it writes the text that comes back to the stream that the answer names, and exits with the answer's status.
- **Its tests hold the process, which the census of `cli` does not:** the one line with its exit status, the rendering on each stream, the variable, the version that its manifest states, a write that the system refuses, and a stream that was closed when the program started. Held by `tests/it/process.rs`.

## Commands

```sh
cargo nextest run -p importa  # the process: its streams and its exit status
```

## Pointers

- [`../AGENTS.md`](../AGENTS.md), the row's rules
- [`../../faces/cli/AGENTS.md`](../../faces/cli/AGENTS.md), the command tree that it composes
