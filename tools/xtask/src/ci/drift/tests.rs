// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{expected, rules};

/// An expectation in the committed form, with `in_force` as the value of
/// `in-force`.
fn stated(in_force: &str) -> String {
    format!(
        "in-force = {in_force}\n\n[held]\nmerge = [\"squash\"]\ncode-owners = true\ncheck = \"ci-ok\"\ncheck-app = 15368\ncheck-up-to-date = true\nforce-push = false\ndeletion = false\nlinear-history = true\n"
    )
}

/// The expectation is read whole, each key with its value.
///
/// Scenario: an expectation that states the rules in force, a pull request
/// squashed with the code owners' review, the check `ci-ok` of the app
/// 15368 on a branch that holds `main`, no force push, no deletion and a
/// linear history.
///
/// Expected behavior:
/// - the six values of `in-force`, `merge`, `code-owners`, `check`,
///   `check-app` and `check-up-to-date` are read as stated;
/// - the three keys that a rule holds by being there each ask for their
///   rule: the rule against a force push, the rule against a deletion, and
///   the rule of a linear history, by the names that GitHub gives them.
#[test]
fn the_expectation_is_read_whole_each_key_with_its_value() {
    let read = expected(&stated("true")).expect("the expectation reads");

    assert!(read.in_force);
    assert_eq!(read.merge, ["squash"]);
    assert!(read.code_owners);
    assert_eq!((read.check.as_str(), read.check_app), ("ci-ok", 15368));
    assert!(read.check_up_to_date);
    assert_eq!(
        read.present,
        ["non_fast_forward", "deletion", "required_linear_history"]
    );
}

/// An expectation that lacks a key, or is not TOML, is refused with what it
/// lacks.
///
/// Scenario: in turn, a text that is no TOML; one with no `[held]`; and the
/// whole form with one line taken out or changed: `in-force` as a word,
/// `merge` as one word, `check-app` as a word, `check-up-to-date` as a
/// word, and no `linear-history`.
///
/// Expected behavior:
/// - the text that is no TOML is refused as such;
/// - each of the others is refused in the sentence beside it, which names
///   the key.
#[test]
fn an_expectation_that_lacks_a_key_is_refused_with_what_it_lacks() {
    let whole = stated("false");
    assert!(expected("in-force = [").is_err_and(|why| why.starts_with("It is not TOML: ")));
    for (text, lacks) in [
        (
            "in-force = false\n".to_owned(),
            "It holds no table `[held]`.",
        ),
        (
            whole.replace("in-force = false", "in-force = \"no\""),
            "It states no `in-force` as `true` or `false`.",
        ),
        (
            whole.replace("merge = [\"squash\"]", "merge = \"squash\""),
            "It states no `merge` as a list of words.",
        ),
        (
            whole.replace("check-app = 15368", "check-app = \"actions\""),
            "It states no `check-app` as a number.",
        ),
        (
            whole.replace("check-up-to-date = true", "check-up-to-date = \"yes\""),
            "It states no `check-up-to-date` as `true` or `false`.",
        ),
        (
            whole.replace("linear-history = true\n", ""),
            "It states no `linear-history` as `true` or `false`.",
        ),
    ] {
        assert_eq!(expected(&text).err(), Some(lacks.to_owned()), "{text}");
    }
}

/// An expectation that states a key that the comparison does not read is
/// refused.
///
/// Scenario: the whole form with one key more, in turn: at the top, a key
/// that says where the rules are declared; and under `[held]`, a number of
/// reviews.
///
/// Expected behavior:
/// - each is refused in the sentence beside it, which names the key: the
///   file states what the comparison reads, and nothing else.
#[test]
fn an_expectation_that_states_another_key_is_refused() {
    let whole = stated("false");
    for (text, refused) in [
        (
            format!("declared-in = \"elsewhere\"\n{whole}"),
            "It states `declared-in`, which the comparison does not read.",
        ),
        (
            format!("{whole}reviews = 1\n"),
            "It states `reviews`, which the comparison does not read.",
        ),
    ] {
        assert_eq!(expected(&text).err(), Some(refused.to_owned()), "{text}");
    }
}

/// A key that allows what its rule forbids asks for no rule.
///
/// Scenario: the whole form with a force push allowed, a deletion allowed
/// and no linear history asked, each in turn.
///
/// Expected behavior:
/// - each leaves out its own rule of the three, and keeps the other two.
#[test]
fn a_key_that_allows_what_its_rule_forbids_asks_for_no_rule() {
    let whole = stated("true");
    for (old, new, kept) in [
        (
            "force-push = false",
            "force-push = true",
            ["deletion", "required_linear_history"],
        ),
        (
            "deletion = false",
            "deletion = true",
            ["non_fast_forward", "required_linear_history"],
        ),
        (
            "linear-history = true",
            "linear-history = false",
            ["non_fast_forward", "deletion"],
        ),
    ] {
        assert_eq!(whole.matches(old).count(), 1, "{old}");

        let read = expected(&whole.replacen(old, new, 1)).expect("the expectation reads");

        assert_eq!(read.present, kept, "{new}");
    }
}

/// An answer that is no list of rules is refused, and never read as no rule.
///
/// Scenario: in turn, an empty text; the object that the API answers an
/// error with; that object inside a list, as the workflow's joining of the
/// answer's pages would write it; a list whose one entry states no type;
/// and an empty list.
///
/// Expected behavior:
/// - the empty text is refused as no JSON;
/// - the object is refused as no list of rules;
/// - the object inside a list, and the entry with no type, are refused as a
///   rule that states no type;
/// - the empty list is read: no rule.
#[test]
fn an_answer_that_is_no_list_of_rules_is_refused() {
    assert!(rules("").is_err_and(|why| why.starts_with("It is not JSON (")));
    assert_eq!(
        rules(r#"{"message":"Not Found","status":"404"}"#),
        Err("It is no list of rules.".to_owned())
    );
    for listed in [
        r#"[{"message":"Not Found","documentation_url":"https://docs.github.com/rest/repos/rules#get-rules-for-a-branch","status":"404"}]"#,
        r#"[{"parameters":{}}]"#,
    ] {
        assert_eq!(
            rules(listed),
            Err("A rule states no `type`.".to_owned()),
            "{listed}"
        );
    }
    assert_eq!(rules("[]"), Ok(Vec::new()));
}
