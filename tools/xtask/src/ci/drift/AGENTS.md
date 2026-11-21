The rules that GitHub holds for `main`, held to what the repository expects: `cargo xtask drift --expected FILE --answer FILE [--summary FILE]`.

## Rules

- **`.github/rules.toml` states whether the rules for `main` are in force and what they hold, and names nothing outside the repository,** so that a run is red when GitHub's answer and the expectation part, either way, and its finding says which change of the expectation mends it. A run never passes in silence: with no rule in force it says so in its summary. A key that the comparison does not read, and an answer that is no list of rules, are a failed tool. Held by `tests.rs` and `../../../tests/verify/ci/hardening/drift.rs`, on answers of the endpoint under `../../../tests/verify/cases/drift/`.
- **`.github/workflows/rules.yml` only asks GitHub and calls the tool: the comparison is `../drift.rs`.** Its token reads the repository's contents and reaches the one step that asks; the tool runs with none. The workflow is held whole by equality with `../../../tests/verify/ci/hardening/rules_table.rs`, as the first workflow is by its own. Held by `../../../tests/verify/ci/hardening/rules_workflow.rs`.

## Commands

```sh
cargo xtask drift --expected .github/rules.toml --answer rules.json  # GitHub's answer for the rules of `main`, held to the expectation
cargo nextest run -p xtask -E 'test(/drift/)'  # the comparison and the second workflow, held
```
