// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{pinned, planned};

/// An action is pinned by a full commit in small letters, and by nothing
/// shorter.
///
/// Scenario: an action named by a commit of 40 digits that holds the
/// first and the last of each range; then by a tag, by 39 digits, by 41,
/// by a commit with a capital, by one with the character after `f`, by a
/// folder of the repository, and by a commit with no action before it.
///
/// Expected behavior:
/// - the first alone is pinned.
#[test]
fn an_action_is_pinned_by_a_full_commit_in_small_letters() {
    let commit = "09af09af09af09af09af09af09af09af09af09af";

    assert!(pinned(&format!("actions/checkout@{commit}")));
    for value in [
        "actions/checkout@v7".to_owned(),
        format!(
            "actions/checkout@{}",
            commit.chars().skip(1).collect::<String>()
        ),
        format!("actions/checkout@{commit}0"),
        format!("actions/checkout@{}", commit.replace('a', "A")),
        format!("actions/checkout@{}", commit.replace('f', "g")),
        "./.github/actions/install".to_owned(),
        format!("@{commit}"),
    ] {
        assert!(!pinned(&value), "{value}");
    }
}

/// The condition that the plan names a job is spelled for that job.
///
/// Scenario: the condition of the job `verify`.
///
/// Expected behavior:
/// - it asks whether the plan's jobs, each between spaces, hold
///   ` verify `.
#[test]
fn the_condition_that_the_plan_names_a_job_is_spelled_for_that_job() {
    assert_eq!(
        planned("verify"),
        "${{ contains(format(' {0} ', needs.plan.outputs.due), ' verify ') }}"
    );
}
