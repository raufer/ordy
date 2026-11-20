The hooks of a coding harness, answered by one command: `cargo xtask hook <event> --host <host>`.

## Rules

- **Every decision of a hook is a function of the types in `event.rs`,** so that it is tested with no program started. Held by the tests of each file here.
- **A harness is one file of translation,** `claude.rs`, so that a second harness adds a file and changes no decision.
- **A hook that judges fails open and says so, and a guard fails closed:** a stop whose `verify` cannot run tells the agent and does not hold it, and a call that a guard cannot read is refused. Held by `hook.rs` and `hook_stop.rs` of `../../tests/verify/`.
- **A second stop in a row ends the turn,** so that no stop loops. Held by `../../tests/verify/hook_stop.rs`.
- **A call that the guard would pass starts no program:** the shim tests for the words of `judged` in `shell.rs` first, and passes a call that holds none. Held by `shell/tests.rs`, which reads the shim.
- **A harness's input is text, and no part of it is run:** `words.rs` reads a command line and expands nothing.
- **No hook builds the tool while it answers:** the shim, `.claude/hooks/hook.sh` from the root, calls the program built for the hashes of `tools/xtask` and `Cargo.lock`, and starts that build behind itself when the program is missing.
- **A list here is the one a page gives:** `edit.rs` holds the files of `GOVERNANCE.md`, and its test reads the page.

## Commands

```sh
cargo xtask hook stop --host claude  # answers a stop from standard input; so do `shell`, `edit` and `start`
sh .claude/hooks/hook.sh build  # builds the program that the hooks call, and waits for it
git config core.hooksPath tools/xtask/hooks  # installs git's own hook, which runs `verify` before a push
cargo nextest run -p xtask -E 'test(/hook/)'  # the hooks' tests and their recorded cases
```
