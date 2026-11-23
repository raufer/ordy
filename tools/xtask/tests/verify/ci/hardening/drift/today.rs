// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed expectation as it stands, against what the endpoint
//! answered for this repository once both its sets of rules were switched
//! on; and an expectation that holds no rule `pull_request`, against answers
//! that hold one or that ask no review.

use xtask::finding::Exit;

use super::case::{EXPECTED, FIX, IN_FORCE, answer, assert_stating, compared, line};

/// What the endpoint answered for this repository once its first set of
/// rules was switched on.
const SWITCHED_ON: &str = include_str!("../../../cases/drift/switched-on.txt");

/// What the endpoint answered for this repository once its second set of
/// rules was switched on too.
const BOTH_SETS: &str = include_str!("../../../cases/drift/both-sets.txt");

/// The committed expectation holds the rules that GitHub answered for this
/// repository once they were switched on, and the run says so.
///
/// Scenario: the committed expectation as it stands, and what the endpoint
/// answered for this repository once both its sets of rules were switched
/// on: five rules; of one set, against a deletion, against a force push, of
/// a linear history, and the check `ci-ok` of the app 15368 required,
/// strict; of the other, a rule `pull_request` that allows a squash alone,
/// asks no code owners' review and no approval, and asks that each thread
/// of a review be resolved.
///
/// Expected behavior:
/// - it exits clean and prints no finding;
/// - its one note says that the rules are in force as the expectation
///   states them, and counts five, and the summary holds the same sentence.
#[test]
fn the_committed_expectation_holds_the_rules_that_github_answered_once_they_were_switched_on() {
    let said = "The rules for `main` are in force as `.github/rules.toml` states them: GitHub holds 5 rule(s).";

    let (run, fake) = compared(EXPECTED.1, answer(BOTH_SETS));

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert_eq!(run.err, [format!("note: {said}")]);
    assert_eq!(fake.written("summary.md"), Some(format!("{said}\n")));
}

/// An expectation that states no way of merging holds that no rule
/// `pull_request` is there, and asks no code owners' review.
///
/// Scenario: the committed expectation with the rules said to be in force
/// and `merge = []`, against the answer of five rules, whose rule
/// `pull_request` allows a squash alone; then against that answer with a
/// second rule `pull_request` that allows a rebase alone, so that no way of
/// merging is allowed by both; then that expectation asking the code
/// owners' review, against what the endpoint answered once the first set of
/// rules was switched on, which holds no rule `pull_request`.
///
/// Expected behavior:
/// - the committed expectation states `in-force` and `merge` once each, and
///   once that no code owners' review is asked;
/// - the answer of five rules ends its list once;
/// - against each of the first two answers, one finding at the line of
///   `merge`: GitHub holds a rule `pull_request`, and `merge` asks for none;
/// - asking the review, one finding at the line of `code-owners`: no rule
///   `pull_request` asks it.
#[test]
fn an_expectation_that_states_no_way_of_merging_holds_that_no_rule_pull_request_is_there() {
    let stated = assert_stating("true", "[]");
    assert_eq!(stated.matches("code-owners = false\n").count(), 1);
    let asking = stated.replacen("code-owners = false\n", "code-owners = true\n", 1);
    let whole = answer(IN_FORCE);
    assert_eq!(whole.matches("\n]").count(), 1);
    let rebase = r#"{"type": "pull_request", "parameters": {"allowed_merge_methods": ["rebase"]}}"#;
    let apart = whole.replacen("\n]", &format!(",\n  {rebase}\n]"), 1);

    let (held, _) = compared(&stated, whole);
    let (disjoint, _) = compared(&stated, &apart);
    let (asked, _) = compared(&asking, answer(SWITCHED_ON));

    let merge = format!(
        "[drift] .github/rules.toml:{}: GitHub holds a rule `pull_request` for `main`, and `merge` in `.github/rules.toml` asks for none. — fix: {FIX}",
        line("merge")
    );
    assert_eq!((held.exit, held.out), (Exit::Findings, vec![merge.clone()]));
    assert_eq!((disjoint.exit, disjoint.out), (Exit::Findings, vec![merge]));
    assert_eq!(
        (asked.exit, asked.out),
        (
            Exit::Findings,
            vec![format!(
                "[drift] .github/rules.toml:{}: No rule `pull_request` for `main` asks the code owners' review, and `code-owners` in `.github/rules.toml` is true. — fix: {FIX}",
                line("code-owners")
            )]
        )
    );
}
