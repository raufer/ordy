# Lints and suppressions

Where the lints are set, what to do with a finding, and the one form of a suppression. Open this when a lint reports your change, before you suppress one, and before you add one to the workspace.

## Set once, and denied

**The workspace's lints are set once, each is denied, and every crate inherits them,** so that `cargo clippy` alone gives the verdict that `cargo xtask verify` gives, and no crate is held to less.

In Rust:

- The table is `[workspace.lints]` of the root [`Cargo.toml`](../../../../Cargo.toml). Each lint there has a comment that says what it is for.
- The thresholds, and the methods that are disallowed, are in [`clippy.toml`](../../../../clippy.toml).
- A crate's manifest states `[lints]` and `workspace = true`, and nothing else under it. A crate never sets a lint of its own.

Exemplar: [`crates/formats/Cargo.toml`](../../../../crates/formats/Cargo.toml).

Held by `cargo::missing_lints_inheritance`, which refuses a manifest with no `[lints]`.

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

## A suppression

**A suppression names its lint and its reason, in place,** so that it is judged where it sits, and fails once it is stale.

A suppression is for the one place that must do what the lint refuses: the one clock, the one writer. It is never a way to pass.

In Rust:

- The form is `#[expect(lint, reason = "…")]`, on the item where the lint fires, and nothing else. `allow` is refused outright.
- The reason says why this place is the exception, in words that would still be true next year. It names the rule it lifts where the rule has an id.
- An `expect` whose lint no longer fires is itself a finding, so a suppression cannot outlive its cause.

Exemplars:

- the tool's one clock, `now` in [`tools/xtask/src/system.rs`](../../../../tools/xtask/src/system.rs): ``reason = "the tool's one clock: every stage reads the time through `System`"``;
- the product's one writer, `main` in [`crates/hosts/importa/src/main.rs`](../../../../crates/hosts/importa/src/main.rs): `reason = "OUT-001: this is the one writer of the one output, and of the one note of a write that failed"`.

Held by `allow_attributes`, `allow_attributes_without_reason` and `unfulfilled_lint_expectations`.

## In tests

A test may panic, since its failure is the panic: [`clippy.toml`](../../../../clippy.toml) admits `unwrap`, `expect`, `panic!` and indexing in tests. Every other lint holds in tests as it does elsewhere, the disallowed methods among them.

## A lint enters with its case

**A lint enters the table with a case that must fail,** so that it is known to bite. [`cases-and-goldens.md`](../../writing-tests/references/cases-and-goldens.md) of `writing-tests` says how the case is recorded.

Held by `every_lint_of_the_table_has_a_case_that_must_fail_and_every_case_a_lint`, in [`tools/xtask/tests/verify/lints.rs`](../../../../tools/xtask/tests/verify/lints.rs). A change to the table is a change to the files that judge a change, which [`GOVERNANCE.md`](../../../../GOVERNANCE.md) lists.
