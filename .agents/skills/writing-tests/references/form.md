# The form of a test

Open this before you write a test's name, its comment or its body, and before you state an expected value.

One test in full, from [`crates/faces/cli/src/answer/tests.rs`](../../../../crates/faces/cli/src/answer/tests.rs):

```rust
/// A setting that is not understood is refused before the leaf's own refusal.
///
/// Scenario: `describe nope`, which the leaf would refuse `unknown_name`, is answered under `IMPORTA_OUTPUT=loud`.
///
/// Expected behavior:
/// - the line is exactly the one below: the refusal `invalid_setting`, with the arguments that the leaf read and no next action;
/// - the exit is `2`, the class of `usage`, and not the `3` of `unknown_name`.
#[test]
fn a_setting_that_is_not_understood_is_refused_before_the_leaf_s_own_refusal() {
    let both = answered("describe nope", Some("loud"));

    assert_eq!(
        both.output().line(),
        r#"{"format_version":1,"ok":false,"command":"importa describe","args":{"name":"nope"},"error":{"code":"usage","reason":"invalid_setting","message":"A setting's value is not one that the setting takes.","details":{"setting":"IMPORTA_OUTPUT","value":"loud","expected":"`json` or `human`"}},"fix":"Set the setting to one of the values that `expected` gives, or unset it.","next_actions":[]}"#
    );
    assert_eq!(both.exit(), 2);
}
```

## A free function, named for the behaviour

**A test is a free function, named for the behaviour and its condition,** so that a failing test's name alone says what broke.

The name is a sentence in snake case: what holds, and when. `a_reader_refuses_a_format_version_that_it_does_not_know`, and never a name that says only which function is called. No type groups tests, and no test relies on another having run. A function that builds an input is a plain function beside the tests, with its own `///`, as `answered` is in the file above.

Held by nothing yet.

## The comment has three parts

**A test's `///` gives one line, a `Scenario:` and an `Expected behavior:` list,** so that a reader knows what is tested and what must hold before reading a line of code.

- **The first line** says what holds, as one sentence in the present tense. It says what the name says.
- **`Scenario:`** says what is given and what is done, in one paragraph.
- **`Expected behavior:`** lists what a caller could observe, one outcome a line, each closed with `;` and the last with a full stop. It speaks the words of the layer under test: a face's test speaks of lines, refusals and exits, never of vectors.

Read the form in the test above, and in [`crates/formats/src/output/tests/registry.rs`](../../../../crates/formats/src/output/tests/registry.rs). Some tests of `tools/xtask` carry no such comment: a test that you write or change carries one.

Held by nothing yet.

## The exact value, from the page

**A test names the exact value it expects, and the value comes from the page, never from a run of the code under test,** so that the test fails when the code and the page differ.

- **Write the value out,** whole: the whole line, the whole table, the whole finding. The test above compares the entire line; `the_seven_exit_classes_have_the_page_s_numbers_names_and_meanings` writes out all seven rows of the page's table.
- **Take it from the page of `docs/spec/`** that states the behaviour. A value that no page gives is not asserted until a page gives it.
- **Never compute the expected value with the code under test,** and never paste what the code printed without reading it against the page. A test whose expected value is the code's own answer cannot fail.
- **For the tool,** whose behaviour no page of `docs/spec/` states, the value is the contract of [`tools/xtask/AGENTS.md`](../../../../tools/xtask/AGENTS.md) and the recorded output of a real run: [`cases-and-goldens.md`](cases-and-goldens.md).

A golden is the one place where a run's text is committed, and it has rules of its own in the same reference.

Held by [`REVIEW.md`](../../../../REVIEW.md), which reports a test that cannot fail. Nothing mechanical holds it.

## The body

**The body reads in three blocks, with a blank line between them:** what is given, the one call under test, what must hold.

- **An assertion in a loop names its case,** as the last argument of the assertion, so that a failure says which member failed: `assert_eq!(keys, declared, "{reason:?}");`.
- **A test may panic,** since its failure is the panic: `unwrap`, `expect`, `panic!` and indexing are admitted in tests by `clippy.toml`.
- **A test asserts what a caller observes,** never a private field.

## Nothing from outside

**A unit test does no input or output, reads no clock and never sleeps,** so that a failure repeats. The clock is a value that the test passes, and a wait is an event that the test gives.

Held by `disallowed_methods`, whose list is in [`clippy.toml`](../../../../clippy.toml): the clock, sleep and the two standard streams. Nothing yet holds a unit test off a file.

## Seen to fail

**A test is seen to fail before it is trusted.** Write it before the code that makes it pass, or break that code in one line and run it. For a fix, the test fails on the code as it was, and the pull request says so under Verification.

Held by nothing yet. [`proving-a-check.md`](proving-a-check.md) gives the breaks that a change owes before it is handed over.
