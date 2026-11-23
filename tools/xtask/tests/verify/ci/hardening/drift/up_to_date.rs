// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a branch must hold `main` before its checks count, held both
//! ways against the rules `required_status_checks`.

use xtask::finding::Exit;

use super::case::{FIX, IN_FORCE, SQUASH, answer, assert_stating, compared, line};

/// Whether a branch must hold `main` before its checks count is held both
/// ways, and asked where any rule asks it.
///
/// Scenario: the committed expectation with the rules said to be in force
/// and a pull request squashed, which asks that a branch hold `main`, and
/// the answer of five rules, whose rule `required_status_checks` asks it,
/// in turn: that rule asking it no longer; that rule gone; and a second
/// rule `required_status_checks`, from another set of rules, that requires
/// the check without asking it, after the first and before it. Then the
/// expectation changed to say that it is not asked, with the five rules.
///
/// Expected behavior:
/// - the committed expectation states `in-force` and `merge` once each, and
///   once that a branch must hold `main`;
/// - the policy, the rule `required_status_checks`, and the list's ends
///   each stand once in the answer before it is changed;
/// - with no rule asking it, one finding at the line of `check-up-to-date`:
///   no rule asks it, and the key is true;
/// - with no rule `required_status_checks`, two findings: the check is not
///   required, at the line of `check`, and no rule asks that a branch hold
///   `main`, at the line of `check-up-to-date`;
/// - with a second rule that does not ask it, in either order, the run is
///   clean: one rule asking it is enough;
/// - with the key false, one finding at its line: a rule asks it, and the
///   key is false.
#[test]
fn whether_a_branch_must_hold_main_before_its_checks_count_is_held_both_ways() {
    let whole = answer(IN_FORCE);
    let policy = r#""strict_required_status_checks_policy": true"#;
    let checks = ",\n  {\"type\": \"required_status_checks\"";
    for stands in [policy, checks, "[\n", "\n]"] {
        assert_eq!(whole.matches(stands).count(), 1, "{stands}");
    }
    let unasked = whole.replacen(
        policy,
        r#""strict_required_status_checks_policy": false"#,
        1,
    );
    let unchecked = whole
        .split_once(checks)
        .map_or_default(|(kept, _)| format!("{kept}\n]\n"));
    let looser = r#"{"type": "required_status_checks", "parameters": {"strict_required_status_checks_policy": false, "required_status_checks": [{"context": "ci-ok", "integration_id": 15368}]}}"#;
    let after = whole.replacen("\n]", &format!(",\n  {looser}\n]"), 1);
    let before = whole.replacen("[\n", &format!("[\n  {looser},\n"), 1);
    let asking = assert_stating("true", SQUASH);
    assert_eq!(asking.matches("check-up-to-date = true\n").count(), 1);
    let waiving = asking.replacen("check-up-to-date = true\n", "check-up-to-date = false\n", 1);

    let (no_rule_asks, _) = compared(&asking, &unasked);
    let (no_rule, _) = compared(&asking, &unchecked);
    let (second, _) = compared(&asking, &after);
    let (first, _) = compared(&asking, &before);
    let (asked, _) = compared(&waiving, whole);

    let at = line("check-up-to-date");
    let no_rule_said = format!(
        "[drift] .github/rules.toml:{at}: No rule `required_status_checks` for `main` asks that a branch hold `main` before its checks count, and `check-up-to-date` in `.github/rules.toml` is true. — fix: {FIX}"
    );
    assert_eq!(
        (no_rule_asks.exit, no_rule_asks.out),
        (Exit::Findings, vec![no_rule_said.clone()])
    );
    assert_eq!(
        (no_rule.exit, no_rule.out),
        (
            Exit::Findings,
            vec![
                format!(
                    "[drift] .github/rules.toml:{}: No rule for `main` requires the check `ci-ok` as the app 15368 reports it, which `.github/rules.toml` holds. — fix: {FIX}",
                    line("check")
                ),
                no_rule_said
            ]
        )
    );
    assert_eq!((second.exit, second.out), (Exit::Clean, Vec::new()));
    assert_eq!((first.exit, first.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        (asked.exit, asked.out),
        (
            Exit::Findings,
            vec![format!(
                "[drift] .github/rules.toml:{at}: A rule `required_status_checks` for `main` asks that a branch hold `main` before its checks count, and `check-up-to-date` in `.github/rules.toml` is false. — fix: {FIX}"
            )]
        )
    );
}
