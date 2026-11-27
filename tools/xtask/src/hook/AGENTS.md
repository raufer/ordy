The hooks of a coding harness, as one command of the tool.

## Rules

- **A decision is a function of the types in `event.rs`, and a harness is one file of translation,** `claude.rs`, so that a second harness changes no decision.
- **A stop fails open and says so, and a guard fails closed:** a call that the program cannot read, or that cannot be placed in a checkout, is refused. Held by `../../tests/verify/hook/`.
- **A stop that finds nothing asks a branch other than `main` to commit, then to ship, once for each state,** so that a finished change reaches `main`: `landing.rs`. Held by `../../tests/verify/hook/landing.rs`.
- **A stop ends at the script's own limit, by the clock or its naps, whichever says more, and rests on no signal:** it returns about a second after its program ends, 0.6 s at the median; `.claude/hooks/hook.sh` says how.
- **A call that the guard would pass starts no program, and no part of a call is run:** the script makes the test of `shell/plain.rs` on the one command of the call's `tool_input`, and starts the program for every call in which it does not find that command, for a command that holds `\u`, and for an input of more than 8,192 characters. It is no check that its input is JSON, which the harness writes.
- **No state leaves an agent unable to mend it:** `.claude/hooks/hook.sh` says how, at its head.
- **A write to a file that `GOVERNANCE.md` lists is refused where no prompt can be shown:** `dontAsk`, `bypassPermissions`, a mode unknown or not given; not under `acceptEdits` or `auto`, where the merge holds those files. The script decides only where `permission_mode` stands once, before `tool_input`, as the harness's own examples put it; otherwise the program decides, and with none the write is refused.
- **The program is built from an export of the commit, each build in a folder of its own, under one lock,** never from the tree: the script says whose the lock is and how it changes hands.
- **The tests under `../../tests/verify/hook/` that run the script start `sh`,** the one exception to the tool's rule on the machine.
- **The table sets `CLAUDE_CODE_DISABLE_SHIP`,** so that the harness's own `/ship` is off for a session started at the top of a checkout. Held by `../../tests/verify/hook/table.rs`.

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
