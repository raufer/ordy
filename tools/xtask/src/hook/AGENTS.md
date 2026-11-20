`cargo xtask hook <event> --host <host>`: the logic of every hook that a coding harness calls, as one command.

## Rules

- **A decision is a function of the types in `event.rs`, and a harness is one file of translation,** `claude.rs`, so that a second harness changes no decision. Held by each file's tests.
- **A hook that judges fails open and says so:** a stop whose `verify` did not run tells the agent why, the turn goes on once, and the next stop ends it. Held by `../../tests/verify/hook/stop.rs`.
- **A guard fails closed:** a call it cannot read, or cannot place in a checkout, is refused. Held by `calls.rs` and `shim/guards.rs` there.
- **A call that the guard would pass starts no program, and no part of a call is run:** the shim makes the test of `shell/plain.rs` on the text. Held by `shim/passes.rs`, which runs the shim.
- **No state leaves an agent unable to mend it:** with the program missing only a judged line is refused, so staging, a stash, a read, `cargo build`, `cargo fmt --all`, `cargo xtask verify --fast`, the shim's `build` and a commit pass, none holding all that a refusal needs; a message that holds `push` goes in a file, `git commit -F`. Held by `shim/passes.rs` and `shim/missing.rs`.
- **The guard does not judge** a word the shell builds as it runs (a variable, an alias, `eval`, `xargs`), a script piped to a shell or run from a file, nor a file that a shell command writes.
- **A write to a file that judges a change is refused where no prompt can be shown:** `dontAsk`, `bypassPermissions`, a mode not known or not given. Under `acceptEdits` and `auto` it is not: the merge holds those files.
- **The files that judge are the ones `GOVERNANCE.md` lists.** Held by the test of `edit.rs`, which reads the page.
- **The program is built from an export of the commit,** never from the tree and never while a hook answers. Held by `shim/missing.rs`.

## Commands

```sh
cargo xtask hook stop --host claude  # answers a stop from standard input; so do `shell`, `edit`, `start`
sh .claude/hooks/hook.sh build  # builds the program that the hooks call, and waits
git config core.hooksPath tools/xtask/hooks  # installs git's own hook, which runs `verify` before a push
cargo nextest run -p xtask -E 'test(/hook/)'  # the hooks' tests, the shim's among them
```
