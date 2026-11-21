// SPDX-License-Identifier: MIT OR Apache-2.0
//! The shell that a script of the workflow runs under: the runner's own
//! bash, and no other, planted in a copy of the committed workflow.

use super::shape::assert_each_is_found;

/// A script runs under no shell but the runner's own.
///
/// Scenario: in turn, the step that judges states a shell under which its
/// script is an argument and never runs; the workflow's top states such a
/// shell as the default of every script; and the job `verify` states one as
/// its own default.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - the step's shell is one finding;
/// - a default at the top is two findings, of `defaults` and of the `shell`
///   under it;
/// - a default of a job is the same two.
#[test]
fn a_script_runs_under_no_shell_but_the_runner_s_own() {
    let found = |key: &str| {
        format!("`{key}` can give a script another shell, under which it is no script at all.")
    };
    let (defaults, shell) = (found("defaults"), found("shell"));
    let judge = "      - name: Judge every stage, a change against its base\n";
    let due = "    if: ${{ contains(format(' {0} ', needs.plan.outputs.due), ' verify ') }}\n";
    assert_each_is_found(&[
        (
            judge,
            &format!("{judge}        shell: true {{0}}\n"),
            &[shell.as_str()],
        ),
        (
            "\njobs:\n",
            "\ndefaults:\n  run:\n    shell: true {0}\n\njobs:\n",
            &[defaults.as_str(), shell.as_str()],
        ),
        (
            due,
            &format!("{due}    defaults:\n      run:\n        shell: sh\n"),
            &[defaults.as_str(), shell.as_str()],
        ),
    ]);
}
