The guard: which shell commands an agent is refused, and what each refusal says to run instead.

## Rules

- **The guard does not judge** a word the shell builds as it runs (a variable, an alias, `eval`, `xargs`); a word that runs its arguments and is not in the table of `wrap.rs` or `cargo.rs`; a script piped to a shell or run from a file; a file that a shell command writes; a `git config` that writes `include.path` or removes the section `core`.
- **Its promise about `main` is a push:** `git update-ref`, `git branch -f` and `git reset --hard` on a local `main` pass, since nothing leaves the machine until a push, which is judged.
