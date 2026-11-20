Asks a model, through the program `perch`, the questions about a change that no lint can answer, with `cargo xtask semantic`.

## Rules

- **Exit `3` is the far side's silence while nothing has fired, and no other exit,** so that a caller fails open on an outage alone: no connection, a `429`, a `5xx`, a scan past its time. Once a unit fires and its base cannot be asked, the tool failed: exit `2`. Held by `../../tests/verify/semantic/exits.rs`.
- **Only what a change brought is a finding:** a unit that also fires on the base's text of its file is inherited, and one under `// perch: ignore[ID] -- why`, or `#` in Python, is dismissed; each is a note. A dismissal that dismisses nothing is `[semantic]`. Held by `../../tests/verify/semantic/change.rs`.
- **A rule lands on the maintainer's word, with `gate: false` and its labelled cases in `.perch/rules/cases.toml`,** so that no model's answer fails a change before it is measured. A finding is exit `1` only under `IMPORTA_SEMANTIC=enforce`, and only of a rule that gates or of the command's own: held by `../../tests/verify/semantic/exits.rs` and `change.rs` beside it.
- **The reader of rule files refuses what it does not read,** so that a mistyped key never passes as no key: each is `[semantic]` at its line, and its rule is put to nothing. Held by the tests of `rules.rs`.
- **perch reads a copy of one file, in a repository of its own under the target directory, and never the tree,** so that a run writes nothing into the tree and no answer depends on another file. Held by `../../tests/verify/semantic/view.rs`.
- **An answer is kept by everything that decides it,** so that a second run asks only of a file that changed. Held by `../../tests/verify/semantic/kept.rs`.

## Commands

```sh
cargo xtask semantic --base origin/main  # the change's files, put to each rule that covers them
cargo xtask semantic --calibrate  # each rule over its labelled cases
cargo nextest run -p xtask -E 'test(/semantic::/)'  # this folder's tests and its recorded cases
```
