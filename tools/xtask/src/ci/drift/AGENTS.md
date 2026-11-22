The rules that GitHub holds for `main`, held to what the repository expects: `cargo xtask drift`.

## Rules

- **`.github/rules.toml` states whether the rules for `main` are in force and what they hold, and names nothing outside the repository,** so that a run is red when GitHub's answer and the expectation part, either way, and its finding, `[drift]`, says which change of the expectation mends it. A run never passes in silence: with no rule in force it says so in its summary. A key that the comparison does not read, and an answer that is no list of rules, are a failed tool. The answer names no one who may bypass a rule, so the comparison cannot hold that nobody does: where the rules are declared holds that. And the rule of the code owners' review asks no one while the tree holds no file of code owners. Held by `tests.rs` and `../../../tests/verify/ci/hardening/drift.rs`, on answers of the endpoint under `../../../tests/verify/cases/drift/`.
- **`.github/workflows/rules.yml` only asks GitHub and calls the tool: the comparison is `../drift.rs`.** It runs each day, and on each push to `main`, so that a difference shows as a red mark on `main`'s own commit: in a public repository GitHub switches a schedule off after sixty days with no activity, and a scheduled run that goes red tells one person and marks no commit. The maintainer looks at its runs. Its token reads the repository's contents and reaches the one step that asks; the tool runs with none. The workflow is held whole by equality with `../../../tests/verify/ci/hardening/rules_table.rs`, as the first workflow is by its own. Held by `../../../tests/verify/ci/hardening/rules_workflow.rs`.

## Commands

```sh
cargo xtask drift --expected .github/rules.toml --answer rules.json  # GitHub's answer for the rules of `main`, held to the expectation
cargo nextest run -p xtask -E 'test(/drift/)'  # the comparison and the second workflow, held
```
