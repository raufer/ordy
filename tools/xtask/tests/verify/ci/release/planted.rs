// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each way in for a credential, planted in a copy of the release's
//! workflow: in another case or another form of YAML, through an escape, an
//! anchor or a context read whole, a key or a form of `with` that the lists
//! do not hold, and each is found by the allow-lists of `credentials.rs`;
//! and the two plain spellings of an upload that the tripwire finds. The
//! faults stand in `planted/faults.rs`, a table for each way in, and each
//! table is a test of its own, so that no one test parses every planted
//! copy of a workflow that long.

mod faults;

use self::faults::{
    ACTIONS, EXPRESSIONS, GRANTS, KEYS, Planted, RUNNERS, TRIGGERS, UPLOADS, VARIABLES,
};
use super::credentials::reaching;
use super::whole::WORKFLOW;
use crate::ci::shape::parse;

/// Holds that the text that each of `faults` replaces stands once in the
/// committed workflow, and that the workflow with that text replaced gives
/// exactly the sentences beside the fault.
fn assert_each_planted_is_found(faults: &[Planted]) {
    for (old, new, expected) in faults {
        let planted = WORKFLOW.replacen(old, new, 1);
        let mut found = reaching(&planted, &parse(&planted));
        found.sort();
        let mut expected: Vec<String> = expected.iter().map(|line| (*line).to_owned()).collect();
        expected.sort();

        assert_eq!(WORKFLOW.matches(old).count(), 1, "{old}");
        assert_eq!(found, expected, "{new}");
    }
}

/// Each variable that an `env` sets where its list does not hold it is
/// found, and so is an `env` given as no map.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `VARIABLES`: `TOOLS` and `TRIPLE` in a step's `env` and
/// `TOOLS` in the workflow's, where a job's alone sets them; `BASH_ENV` in
/// the workflow's `env` and in a job's; and a step's `env` and the
/// workflow's given as no map.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_variable_that_an_env_sets_where_its_list_does_not_hold_it_is_found() {
    assert_each_planted_is_found(&VARIABLES);
}

/// Each secret or context that an expression or a condition reads is
/// found, in any spelling.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `EXPRESSIONS`: a secret read in upper, mixed and lower
/// case, as an index and through an escape of YAML; the run's context read
/// whole and its token as an index; a secret in a job's `env` and in its
/// outputs; and a step's condition written bare, which reads a secret.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_secret_or_context_that_an_expression_reads_is_found() {
    assert_each_planted_is_found(&EXPRESSIONS);
}

/// A trigger beside the start by hand is found, and the start by hand
/// alone, in each of its spellings, is not.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `TRIGGERS`: `workflow_call` beside the start by hand as a
/// list and as a map, inputs given to it, and a push of a tag beside it;
/// and the start by hand alone as a string, a list and an empty map, the
/// controls.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it: the start
///   by hand alone as a string, a list or an empty map gives none.
#[test]
fn a_trigger_beside_the_start_by_hand_is_found_and_the_start_by_hand_alone_is_not() {
    assert_each_planted_is_found(&TRIGGERS);
}

/// Each permission or environment granted beyond the lists is found, in
/// any spelling.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `GRANTS`: `environment` in another case, quoted, through
/// an anchor and through a merge key; an identity token in either case;
/// permissions given by an expression and given twice; and `write-all` at
/// the top.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it, and the
///   one that gives permissions twice, which does not parse, gives that it
///   does not read.
#[test]
fn each_permission_or_environment_granted_beyond_the_lists_is_found() {
    assert_each_planted_is_found(&GRANTS);
}

/// Each key that the lists do not hold, and each shell but bash, is found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `KEYS`: a step's own `shell`; a job that calls another
/// workflow; `secrets`, `container`, `services` and `if` on a job;
/// `defaults` and `run-name` at the top; and a job's `defaults` with
/// another shell.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_key_that_the_lists_do_not_hold_and_each_shell_but_bash_is_found() {
    assert_each_planted_is_found(&KEYS);
}

/// Each action, and each form of `with`, that the lists do not hold is
/// found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `ACTIONS`: a local action; the checkout at another commit,
/// with its credentials kept and with a token given; and an artefact kept
/// for two days, with a key more, and fetched by its name.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_action_and_each_form_of_with_that_the_lists_do_not_hold_is_found() {
    assert_each_planted_is_found(&ACTIONS);
}

/// Each runner that the lists do not hold is found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `RUNNERS`: a job on a runner of its own, on another
/// hosted label, and on `ubuntu-latest`, which GitHub moves.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_runner_that_the_lists_do_not_hold_is_found() {
    assert_each_planted_is_found(&RUNNERS);
}

/// Each plain spelling of an upload is found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `UPLOADS`: the plain spellings `uv publish` and
/// `curl --upload-file`, each added to a script.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_plain_spelling_of_an_upload_is_found() {
    assert_each_planted_is_found(&UPLOADS);
}
