# Proving that a check bites

A test that passes shows that the code agrees with the test. It does not show that the test would notice the code going wrong. Open this when you add a lint, a stage, a check of a census, a member of a list, a range or an order, and before you hand a change over.

Each rule below is a way in which code was broken on purpose and no test failed.

## A planted case for each branch

**A check enters with a planted case for each of its branches, and a control that it passes,** so that every finding it can give has been seen to be given.

A check is a function that looks for faults and returns what it found. Each `if` that adds a finding is a branch. A branch with no planted case may never fire, and nobody would know.

How:

1. Write the check so that it runs on any input of its kind, and returns its findings as values.
2. Make one input that is right, and hold that the check finds nothing in it: the control.
3. For each branch, change one thing of the right input, and hold the exact finding that the change gives.
4. Count the branches of the check against the planted cases: no branch is without one, and a branch that two conditions reach has one for each.

Exemplar: `declarations`, in [`crates/faces/cli/tests/it/census.rs`](../../../../crates/faces/cli/tests/it/census.rs), adds a finding in seven places. `a_leaf_whose_declarations_are_not_in_the_page_s_form_is_found`, in [`crates/faces/cli/tests/it/planted.rs`](../../../../crates/faces/cli/tests/it/planted.rs), plants a leaf nine times, one fault each, and holds the one sentence that each gives: the path's two conditions and the two schemas each have their own. `well_made`, in the same file, is the control: the planted leaf made well passes every check.

Held by nothing yet in general. For the census, [`crates/faces/cli/AGENTS.md`](../../../../crates/faces/cli/AGENTS.md) states it as the crate's rule.

## A list member by member, a range at both ends

**A list is tested member by member, and a range at both its ends and just outside them,** so that dropping one member, or moving one end by one, fails a test.

- **A list:** the test names every member and what is expected of each. A test of the first member alone passes when the last is deleted.
- **A range:** the test covers the first value, the last value, the value just below the first and the value just above the last. A test of a value in the middle passes when an end moves.
- **A bound:** the test covers the largest value that passes and the smallest that fails.

Exemplars:

- `the_seven_exit_classes_have_the_page_s_numbers_names_and_meanings`, in [`crates/formats/src/output/tests/registry.rs`](../../../../crates/formats/src/output/tests/registry.rs), writes out every class of the page's table.
- `a_line_escapes_every_character_that_the_page_names_and_no_character_beside_them`, in [`crates/formats/src/output/tests/line.rs`](../../../../crates/formats/src/output/tests/line.rs), goes through every character of each of the page's six ranges, and then the ten characters that stand just outside them.
- `a_reader_reads_a_line_that_nests_64_levels_and_refuses_one_that_nests_65`, in [`crates/formats/src/output/tests/read.rs`](../../../../crates/formats/src/output/tests/read.rs), reads at the bound and refuses one past it.

Held by nothing yet.

## An order through its last step

**A stated order is tested through its last step,** so that two steps swapped anywhere in it fail a test.

An order of four steps has three pairs of neighbours. Each pair needs an input that meets both steps, and a test that the earlier one wins. A test of the first pair alone passes when the last two are swapped.

Exemplar: statement 5.3 of [`docs/spec/output.md`](../../../../docs/spec/output.md) orders four refusals: `unknown_command`, then `unknown_option`, then `invalid_setting`, then the leaf's own. Each pair has its test:

- the path before the option: `an_option_that_no_command_takes_is_refused_unknown_option_after_the_path_is_found`, in [`crates/faces/cli/src/line/tests.rs`](../../../../crates/faces/cli/src/line/tests.rs);
- the command line before the setting: `a_line_that_the_reader_refuses_is_refused_for_the_line_first`, in [`crates/faces/cli/src/answer/tests.rs`](../../../../crates/faces/cli/src/answer/tests.rs);
- the setting before the leaf: `a_setting_that_is_not_understood_is_refused_before_the_leaf_s_own_refusal`, in the same file.

Held by nothing yet.

## A named test is opened

**A statement that names the test that holds it is checked by opening the test,** so that no page, hub or comment promises what nothing checks.

When you write "held by" and a test's name or file, open the test and ask one question: if the statement were made false in the code, would this test fail? A test that touches the same function is not enough. If the answer is no, write the test, or say that nothing holds the statement.

The same holds when you change a test that some statement names: read the statement, and keep the test holding it.

Exemplar: section 10 of [`docs/spec/output.md`](../../../../docs/spec/output.md) names what holds each statement of the page, and says so plainly where it is no test: "the code alone", "no test: it is the rule for whoever changes the format".

Held by nothing yet.

## No setting lets a test pass

**No setting of the environment lets a test pass,** so that a green run means the same on every machine.

A test that rewrites what it compares with when a variable is set passes on any change, wherever that variable is set. So:

- such a variable is one entry of `VARIABLES`, in [`tools/xtask/src/rewrite.rs`](../../../../tools/xtask/src/rewrite.rs), and `cargo xtask verify` starts the tests without it;
- the tree's cargo configuration sets none: an entry for one is the finding `[rewrite]`;
- a test reads no other variable to decide what it asserts, how much it asserts, or whether it runs;
- for the Python member, pytest starts without the caller's `PYTEST_ADDOPTS` and `PYTEST_PLUGINS`, and a `pytest.ini` or the like beside the project is a finding.

Exemplar: `the_stages_that_run_tests_start_their_programs_without_the_variable` and `an_entry_for_the_variable_in_the_tree_s_cargo_configuration_is_a_finding_and_no_test_starts`, in [`tools/xtask/tests/verify/rewrite.rs`](../../../../tools/xtask/tests/verify/rewrite.rs).

Held by `[rewrite]` and those tests, for the listed variables; and by the stage `pytest`: `the_caller_s_pytest_addopts_hides_no_test` and `a_pytest_ini_beside_the_project_hides_no_test_and_is_refused`, in [`tools/xtask/tests/verify/python/hidden.rs`](../../../../tools/xtask/tests/verify/python/hidden.rs). [`tools/xtask/src/stages/AGENTS.md`](../../../../tools/xtask/src/stages/AGENTS.md) says what is not judged: a `runner` of the tree's cargo configuration, a test's own code, and the configuration that cargo reads outside the tree.

## Broken on purpose before it is handed over

**Before a change is handed over, each judgment it adds is broken on purpose, and a named test must fail,** so that what review finds is not what one more run would have found.

A judgment is anything the change decides: a branch of a check, a member of a list, an end of a range, a step of an order, a condition of a refusal.

For each one:

1. Make the one-line break that the judgment guards against: delete the branch, drop the member, move the end by one, swap the two steps, invert the condition.
2. Run the crate's tests.
3. A named test fails: note the break and the test. No test fails: a test is missing. Write it, see it fail on the break, and go on.
4. Restore the code, and see the tests pass.

Say each break, and the test that failed for it, in the pull request under Verification.

Held by nothing yet.
