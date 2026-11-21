# Lints and suppressions

Where the lints are set, what to do with a finding, the one form of a suppression, and the list of the findings that are let stand. Open this when a lint reports your change, before you suppress one or list one, and before you add one to the workspace.

## Set once, and denied

**The workspace's lints are set once, each is denied, and every crate inherits them,** so that `cargo clippy` alone gives the verdict that `cargo xtask verify` gives, and no crate is held to less.

In Rust:

- The workspace's lints are `[workspace.lints]` of the root [`Cargo.toml`](../../../../Cargo.toml). Each lint there has a comment that says what it is for.
- The thresholds, and the methods that are disallowed, are in [`clippy.toml`](../../../../clippy.toml).
- A crate's manifest states `[lints]` and `workspace = true`, and nothing else under it. A crate never sets a lint of its own.

Exemplar: [`crates/formats/Cargo.toml`](../../../../crates/formats/Cargo.toml).

In Python: [`python/pyproject.toml`](../../../../python/pyproject.toml) is the one configuration of every tool, and it selects every rule family of ruff, less the exceptions that it lists, each with its reason.

Held by `cargo::missing_lints_inheritance`, which refuses a manifest with no `[lints]`, and by `LINTS-001`, in the stage `inheritance`, for a manifest whose own `lints` do not inherit: `a_crate_whose_own_lints_do_not_inherit_is_found_at_the_line_that_names_them`, in [`tools/xtask/tests/verify/rules/inheritance.rs`](../../../../tools/xtask/tests/verify/rules/inheritance.rs). In Python, a file beside `pyproject.toml` that would configure a tool is a finding of that tool's stage: `a_file_beside_the_project_that_would_configure_a_tool_is_that_tool_s_finding`, in [`tools/xtask/tests/verify/python/pinned.rs`](../../../../tools/xtask/tests/verify/python/pinned.rs).

## A finding is mended in the code

**A finding of a lint is mended by changing the code,** because the lint states a rule of the repository, and the code is what is wrong.

Read the finding's fix first. Then change the code so that the lint no longer fires:

| The lint refuses | Write |
|---|---|
| `unwrap`, `expect`, an index | a `match`, a `let … else`, `get`: [`failure.md`](failure.md) |
| a wildcard arm | each variant, by name |
| a function past 80 lines | two functions, each named for what it does |
| an item with no doc comment | the doc comment: [`documentation.md`](documentation.md) |
| a call to the clock or to a standard stream | the value that gives it, as a parameter |

## A finding let stand

**A finding that is let stand is an entry of `known.toml`, with its reason, and the list only shrinks,** so that it is seen until it is mended, and none joins it in silence.

- **An entry is no suppression.** The finding is not reported while its entry stands, and an entry whose finding is gone is itself a finding, `[known]`: the entry leaves in the change that mends the code.
- **An entry that the base lacks is `KNOWN-001`,** and so is a `size` raised above the base's, until a commit of the branch carries `Known-Finding: <LINT> "<key>" <reason>`, which names that one entry and says why.
- **Mend first.** The list only shrinks: an entry is the exception, and its reason says why the finding stands.

The first lines of [`known.toml`](../../../../known.toml) give an entry's form, and [`tools/xtask/src/known/AGENTS.md`](../../../../tools/xtask/src/known/AGENTS.md) which lints may be listed.

Held by `KNOWN-001` and `[known]`, in the stage `known`: `an_entry_the_base_lacks_is_known_001_without_a_trailer_and_its_finding_is_not_reported` and `an_entry_whose_finding_is_gone_is_a_finding_of_the_list`, in [`tools/xtask/tests/verify/known.rs`](../../../../tools/xtask/tests/verify/known.rs).

## A suppression

**A suppression names its lint and its reason, in place, in one form,** so that it is judged where it sits, and fails once it is stale.

A suppression is for the one place that must do what the lint refuses: the one clock, the one writer. It is never a way to pass.

In Rust:

- The form is `#[expect(lint, reason = "…")]`, on the item where the lint fires, and nothing else. A reason is a string with a letter or a digit in it.
- `allow` is refused wherever it stands, and so is an `expect` that names no reason: inner or outer, and given by a `cfg_attr` whatever its condition.
- A `cfg`, a `cfg_attr` or a `cfg!` whose condition names `clippy` is refused too: what stands under it is never shown to Clippy, which is a suppression by another road.
- `rustfmt::skip` names no lint, so its reason stands beside it: a `//` comment after it, on its own line.
- The reason says why this place is the exception, in words that would still be true next year. It names the rule it lifts where the rule has an id.
- An `expect` whose lint no longer fires is itself a finding, so a suppression cannot outlive its cause.

Exemplars:

- the tool's one clock, `now` in [`tools/xtask/src/system.rs`](../../../../tools/xtask/src/system.rs): ``reason = "the tool's one clock: every stage reads the time through `System`"``;
- the product's one writer, `main` in [`crates/hosts/importa/src/main.rs`](../../../../crates/hosts/importa/src/main.rs): `reason = "OUT-001: this is the one writer of the one output, and of the one note of a write that failed"`.

In Python: a directive of one of the member's tools names its code, on the line that it applies to, under a comment on the line directly above that says why: `# noqa: CODE` for ruff, and `# pyright: ignore[rule]` for pyright. `# type: ignore` is refused, with a code or with none. [`python/AGENTS.md`](../../../../python/AGENTS.md) states the rule.

No trailer admits a suppression: it carries its reason in place.

Held by `LINTS-002`, in the stage `source`, for the one form in both languages. [`suppression.rs`](../../../../tools/xtask/src/stages/source/suppression.rs) states each form that it refuses and what it does not see, and `each_place_of_unsafe_and_each_suppression_in_another_form_is_one_finding` and `a_python_directive_with_no_comment_on_the_line_above_is_one_finding`, in [`tools/xtask/tests/verify/source/forms.rs`](../../../../tools/xtask/tests/verify/source/forms.rs), plant them.

Clippy and the compiler hold an `allow`, an `expect` with no reason and an `expect` that no longer fires too, for what a build applies: `allow_attributes`, `allow_attributes_without_reason` and `unfulfilled_lint_expectations`. In Python, ruff's `PGH003`, `PGH004` and `RUF100` and pyright's `reportUnnecessaryTypeIgnoreComment` refuse a directive that names no code and one that silences nothing, through the stages `ruff` and `pyright`: `a_diagnostic_of_ruff_is_a_finding_under_ruff_s_own_code` and `an_error_of_pyright_in_strict_mode_is_a_finding_under_pyright_s_rule`, in [`tools/xtask/tests/verify/python.rs`](../../../../tools/xtask/tests/verify/python.rs), show that each tool's diagnostic is a finding.

## In tests

A test may panic, since its failure is the panic: [`clippy.toml`](../../../../clippy.toml) admits `unwrap`, `expect`, `panic!` and indexing in tests. Every other lint holds in tests as it does elsewhere, the disallowed methods among them.

## A lint enters with its case

**A lint enters with a case that must fail,** so that it is known to bite: a lint of the compiler, Clippy, rustdoc or cargo as it enters the workspace's lints, and a lint of the tool as it enters the tool's table of lints, [`tools/xtask/src/lints.rs`](../../../../tools/xtask/src/lints.rs). [`cases-and-goldens.md`](../../writing-tests/references/cases-and-goldens.md) of `writing-tests` says how the case is recorded.

Held by `every_lint_of_the_table_has_a_case_that_must_fail_and_every_case_a_lint`, in [`tools/xtask/tests/verify/lints.rs`](../../../../tools/xtask/tests/verify/lints.rs), for the workspace's lints; and by `every_lint_of_the_table_has_a_case_that_must_fail`, in [`tools/xtask/tests/verify/table/census.rs`](../../../../tools/xtask/tests/verify/table/census.rs), for the tool's table of lints. A change to either is a change to the files that judge a change, which [`GOVERNANCE.md`](../../../../GOVERNANCE.md) lists.
