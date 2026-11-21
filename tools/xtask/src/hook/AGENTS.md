The hooks of a coding harness, as one command of the tool.

## Rules

- **A decision is a function of the types in `event.rs`, and a harness is one file of translation,** `claude.rs`, so that a second harness changes no decision.
- **A stop fails open and says so, and a guard fails closed:** a call that a guard cannot read or place in a checkout is refused. Held by `../../tests/verify/hook/`.
- **A call that the guard would pass starts no program, and no part of a call is run:** the script makes the test of `shell/plain.rs` on the call's command, else on the whole input, and hands an input of more than 8,192 characters to the program unread.
- **No state leaves an agent unable to mend it:** with the program missing only a judged line is refused, and the refusal says which; where no cache folder can be written, the program is built under the checkout's own build folder.
- **The guard does not judge** a word the shell builds as it runs (a variable, an alias, `eval`, `xargs`); a word that runs its arguments and is not in the table of `shell/wrap.rs` or `shell/cargo.rs`; a script piped to a shell or run from a file; a file that a shell command writes; a `git config` that writes `include.path` or removes the section `core`.
- **Its promise about `main` is a push:** `git update-ref`, `git branch -f` and `git reset --hard` on a local `main` pass, since nothing leaves the machine until a push, which is judged.
- **A write to a file that `GOVERNANCE.md` lists is refused where no prompt can be shown:** `dontAsk`, `bypassPermissions`, a mode unknown or not given; not under `acceptEdits` or `auto`, where the merge holds those files. The script decides only where `permission_mode` stands once, before `tool_input`, as the harness's own examples put it; otherwise the program decides, and with none the write is refused.
- **The program is built from an export of the commit, under one lock,** never from the tree.
- **The tests under `../../tests/verify/hook/` that run the script start `sh`,** the one exception to the tool's rule on the machine.

## Commands

```sh
cargo xtask hook stop --host claude  # answers a stop from standard input; so do `shell`, `edit`, `start`
sh .claude/hooks/hook.sh build  # builds the program that the hooks call, and waits
git config core.hooksPath tools/xtask/hooks  # installs git's own hook
```
