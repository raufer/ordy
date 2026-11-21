Asks a model, through `perch`, what no lint can answer about a change, with `cargo xtask semantic`.

## Rules

- **Exit `3` is the far side's silence while nothing has fired, and no other exit,** so that a caller fails open on an outage alone; once a unit fired, silence is exit `2`. Node ends a scan past its time on POSIX systems alone. Held by `../../tests/verify/semantic/exits.rs`.
- **Only what a change brought is a finding.** A unit that fires at the base too is inherited: as many of a name as fire there, in the order they stand, since a unit's full identity waits for the reader of syntax. One directly under `// perch: ignore[ID] -- why`, `#` in Python, is dismissed. Held by `../../tests/verify/semantic/change.rs`.
- **The base is asked under the head's rules,** so no run judges a rule that its own change weakens: a note names each, and a reader judges it.
- **A covered file is read, or the run says why not:** a failed tool where perch would skip it, a `[semantic]` finding for a link or a file that is no text. A test that a macro makes is read by nothing and held by review: a note names its file.
- **The command's own findings, `[semantic]`, are exit `1` under either mode;** `IMPORTA_SEMANTIC=enforce` adds a rule's that gates. Held by `../../tests/verify/semantic/own.rs`.
- **A rule lands on the maintainer's word, with `gate: false` and its cases in `.perch/rules/cases.toml`.** The rules in force are advice. "Rule" and "gate" are perch's words, said here of perch's things alone.
- **Rule files are read by a parser of YAML, and a rule with a fault is put to nothing.** Held by the tests of `rules.rs`.
- **perch is installed from the lock in `../../perch/`, by `npm ci --ignore-scripts`, and `doctor` fetches nothing** (`PIN-001`). Held by `../../tests/verify/semantic/install.rs`.
- **perch reads a copy of one file, in a view under the target directory that holds only files that lie inside it and is removed after its scan.** Held by `../../tests/verify/semantic/view.rs`.
- **An answer is kept by everything that decides it.** Held by `../../tests/verify/semantic/kept.rs`.

## Commands

```sh
cargo xtask semantic --base origin/main  # a change's files, put to each rule that covers them
cargo xtask semantic --calibrate  # each rule over its labelled cases
cargo nextest run -p xtask -E 'test(/semantic::/)'
```
