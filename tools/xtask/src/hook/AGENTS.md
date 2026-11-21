The hooks of a coding harness, as one command of the tool.

## Rules

- **A decision is a function of the types in `event.rs`, and a harness is one file of translation,** `claude.rs`, so that a second harness changes no decision.
- **A stop fails open and says so, and a guard fails closed:** a call that a guard cannot read or place in a checkout is refused. Held by `../../tests/verify/hook/`.
- **A stop ends at the script's own limit, and rests on no signal:** `.claude/hooks/hook.sh` says how, where it starts its watch.
- **A call that the guard would pass starts no program, and no part of a call is run:** the script makes the test of `shell/plain.rs` on the one command of the call's `tool_input`, and hands the program untested any other call, a command that holds `\u`, and an input of more than 8,192 characters.
- **No state leaves an agent unable to mend it:** with the program missing only a judged line is refused, and the refusal says which; where no cache folder can be written, the program is built under the checkout's own build folder.
- **A write to a file that `GOVERNANCE.md` lists is refused where no prompt can be shown:** `dontAsk`, `bypassPermissions`, a mode unknown or not given; not under `acceptEdits` or `auto`, where the merge holds those files. The script decides only where `permission_mode` stands once, before `tool_input`, as the harness's own examples put it; otherwise the program decides, and with none the write is refused.
- **The program is built from an export of the commit, each build in a folder of its own, under one lock,** never from the tree: a lock whose owner is gone is taken over at once, and any lock after 30 minutes; a refusal names the lock and the command that removes it.
- **The tests under `../../tests/verify/hook/` that run the script start `sh`,** the one exception to the tool's rule on the machine.

## Map

<!-- begin generated map -->
- [`shell/`](shell/AGENTS.md): the guard: which shell commands an agent is refused, and what each refusal says to run instead.
<!-- end generated map -->

## Commands

```sh
cargo xtask hook stop --host claude  # answers a stop from standard input; so do `shell`, `edit`, `start`
sh .claude/hooks/hook.sh build  # builds the program that the hooks call, and waits
git config core.hooksPath tools/xtask/hooks  # installs git's own hook
```
