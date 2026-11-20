Asks a model, through the program `perch`, the questions about a change that no lint can answer, with `cargo xtask semantic`.

## Rules

- **Exit `3` is the far side's silence while nothing has fired, and no other exit,** so that a caller fails open on an outage alone: no connection, a `429`, a `5xx`, a scan past its time, which Node ends on POSIX systems alone. Once a unit fires and its base cannot be asked, the tool failed: exit `2`. Held by `../../tests/verify/semantic/exits.rs`.
- **Only what a change brought is a finding:** a unit that also fires on the base's text is inherited, and one under `// perch: ignore[ID] -- why`, or `#` in Python, is dismissed; each is a note. Held by `../../tests/verify/semantic/change.rs`.
- **The mode softens only what the model says:** a rule's finding is exit `1` under `IMPORTA_SEMANTIC=enforce` where the rule gates, and the command's own, `[semantic]`, under either mode, since a machine knows it. Held by `../../tests/verify/semantic/own.rs`.
- **A rule lands on the maintainer's word, with `gate: false` and its labelled cases in `.perch/rules/cases.toml`,** so that no answer fails a change before it is measured. "Rule" and "gate" are perch's words, said here of perch's things alone.
- **The reader of rule files refuses what it does not read,** so that a mistyped key never passes as no key. Held by the tests of `rules.rs`.
- **perch is installed from the lock in `../../perch/`, by `npm ci --ignore-scripts`, under the target directory, and `doctor` fetches nothing,** so that every package and parser it runs on is fixed by a committed digest (`PIN-001`). Held by `../../tests/verify/semantic/install.rs` and `pinned.rs` beside it.
- **perch reads a copy of one file, in a repository of its own under the target directory, never the tree,** so that no answer depends on another file. Held by `../../tests/verify/semantic/view.rs`.
- **An answer is kept by everything that decides it,** so that a second run asks only of a file that changed. Held by `../../tests/verify/semantic/kept.rs`.

## Commands

```sh
cargo xtask semantic --base origin/main  # the change's files, put to each rule that covers them
cargo xtask semantic --calibrate  # each rule over its labelled cases
cargo nextest run -p xtask -E 'test(/semantic::/)'  # this folder's tests and its recorded cases
```
