Asks a model, through `perch`, what no lint can answer about a change, with `cargo xtask semantic`.

## Rules

- **Exit `3` is the far side's silence while nothing has fired, and no other exit,** so a caller fails open on an outage alone; once a unit fired, silence is exit `2`. Held by `../../tests/verify/semantic/exits.rs`.
- **Only what a change brought is a finding.** A unit that fires at the base too is inherited, as many of a name as fire there. One directly under `// perch: ignore[ID] -- why` is dismissed. Held by `../../tests/verify/semantic/change.rs`.
- **The base is asked under the head's rules,** so no run judges a rule that its own change weakens: a note names each, and each that gates from the change.
- **A covered file is read, or the run says why not:** a failed tool where perch would skip it, a `[semantic]` finding for a link or a file that is no text. A macro's test is held by review: a note names its file.
- **The command's own findings, `[semantic]`, are exit `1` under either mode;** `IMPORTA_SEMANTIC=enforce` adds a rule's that gates. Held by `../../tests/verify/semantic/own.rs`.
- **A rule lands on the maintainer's word, with `gate: false` and its cases in `.perch/rules/cases.toml`.** The rules in force are advice. "Rule" and "gate" are perch's words.
- **The stage `semantic-files` of `verify` judges the rule files and their cases as the command does with no far side,** each fault that `rules/whole.rs` lists; it judges nothing that a model answers. A rule with a fault is put to nothing. Held by `../../tests/verify/semantic/stage.rs`.
- **A rule of whole files with a document and no case fires by two answers of three,** since one answer moves; a change's run asks no third where two agree. Held by `../../tests/verify/semantic/change/thrice.rs`.
- **perch is installed from the lock in `../../perch/`, by `npm ci --ignore-scripts`, and `doctor` fetches nothing** (`PIN-001`). Held by `../../tests/verify/semantic/install.rs`.
- **perch reads a copy of one file, in a view that is removed after its scan.** Held by `../../tests/verify/semantic/view.rs`.
- **An answer is kept by everything that decides it.** Held by `../../tests/verify/semantic/kept.rs`.

## Commands

```sh
cargo xtask semantic --base origin/main
cargo xtask semantic --calibrate
cargo nextest run -p xtask -E 'test(/semantic::/)'
```
