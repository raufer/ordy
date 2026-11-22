// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that GitHub holds for `main`, compared with the repository's
//! expectation through `cargo xtask drift` on the fake machine. Of the
//! answers under `cases/drift/`, `today.txt` is what the endpoint answered
//! for this repository, when no rule was in force; `in-force.txt` is in the
//! endpoint's own form for rules in force, since this one has none.

use xtask::finding::Exit;

use crate::ci::ask;
use crate::fake::{Fake, Run};

/// The expectation, as committed, and its path from the root.
const EXPECTED: (&str, &str) = (
    ".github/rules.toml",
    include_str!("../../../../../../.github/rules.toml"),
);

/// What the endpoint answered for this repository: no rule.
const TODAY: &str = include_str!("../../cases/drift/today.txt");

/// An answer with the five rules that the expectation holds, in force.
const IN_FORCE: &str = include_str!("../../cases/drift/in-force.txt");

/// What the endpoint adds to each rule of the answer in force: its source.
const SOURCE: &str = r#""ruleset_source_type": "Organization", "ruleset_source": "an-organisation", "ruleset_id": 1"#;

/// The fix of every finding of a difference in what the rules hold.
const FIX: &str = "Have the rules for `main` brought back to what `.github/rules.toml` states; or, where they were changed on purpose, change `.github/rules.toml` in a change that says why.";

/// The answer of a case: its text after the licence line.
fn answer(case: &str) -> &str {
    case.split_once('\n').map_or(case, |(_, answer)| answer)
}

/// Returns the committed expectation saying that the rules are in force;
/// holds that it says once that they are not.
fn assert_in_force() -> String {
    assert_eq!(EXPECTED.1.matches("in-force = false\n").count(), 1);
    EXPECTED
        .1
        .replacen("in-force = false\n", "in-force = true\n", 1)
}

/// Returns the run of `drift` over `expected` and `answer`, with a summary
/// to write, and its machine.
fn compared(expected: &str, answer: &str) -> (Run, Fake) {
    let fake = Fake::clean()
        .with_file(EXPECTED.0, expected)
        .with_file("rules.json", answer);
    let run = ask(
        &[
            "drift",
            "--expected",
            EXPECTED.0,
            "--answer",
            "rules.json",
            "--summary",
            "summary.md",
        ],
        &fake,
    );
    (run, fake)
}

/// Today the rules are not in force, and the run says so and passes.
///
/// Scenario: the committed expectation, which says that the rules are not
/// in force yet, and what the endpoint answered for this repository: no
/// rule.
///
/// Expected behavior:
/// - the expectation says `in-force = false`, and the answer is `[]`;
/// - it exits clean and prints no finding;
/// - its one note is exactly the sentence below, and the summary holds the
///   same sentence: the run does not pass in silence;
/// - it starts no program.
#[test]
fn today_the_rules_are_not_in_force_and_the_run_says_so() {
    let said = "The rules for `main` are not in force yet: GitHub holds none, as `.github/rules.toml` says. Until they are, nothing but the reading of each change holds what reaches `main`.";
    assert!(EXPECTED.1.contains("\nin-force = false\n"));
    assert_eq!(answer(TODAY).trim(), "[]");

    let (run, fake) = compared(EXPECTED.1, answer(TODAY));

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert_eq!(run.err, [format!("note: {said}")]);
    assert_eq!(fake.written("summary.md"), Some(format!("{said}\n")));
    assert_eq!(fake.lines(""), Vec::<String>::new());
}

/// Rules in force while the expectation says none is a finding, and so is
/// no rule while it says that they are in force.
///
/// Scenario: the committed expectation with an answer of five rules; then
/// the expectation with the rules said to be in force, and no rule.
///
/// Expected behavior:
/// - the committed expectation says once that the rules are not in force;
/// - each exits with one finding, at the line of `in-force`, the twelfth;
/// - the first says how many rules GitHub holds, and its fix which line of
///   the expectation to set once the rules were switched on;
/// - the second says that GitHub holds none, and its fix which line to set
///   where they were switched off on purpose;
/// - the summary of each says that the rules are not as the expectation
///   states them, and under that sentence holds the finding itself, with
///   its fix.
#[test]
fn an_expectation_and_an_answer_that_disagree_on_whether_rules_are_in_force_are_a_finding() {
    let (behind, first) = compared(EXPECTED.1, answer(IN_FORCE));
    let (gone, second) = compared(&assert_in_force(), "[]");

    assert_eq!(behind.exit, Exit::Findings);
    assert_eq!(
        behind.out,
        [
            "[drift] .github/rules.toml:12: GitHub holds 5 rule(s) for `main`, and `.github/rules.toml` says that the rules are not in force yet. — fix: Set `in-force = true` in `.github/rules.toml`, in the change that follows the rules being switched on; or have them switched off, where they were not meant to be on."
        ]
    );
    assert_eq!(gone.exit, Exit::Findings);
    assert_eq!(
        gone.out,
        [
            "[drift] .github/rules.toml:12: GitHub holds no rule for `main`, and `.github/rules.toml` says that the rules are in force. — fix: Have the rules for `main` switched on again; or, where they were switched off on purpose, set `in-force = false` in `.github/rules.toml`, in a change that says why."
        ]
    );
    let summary = "The rules for `main` are not as `.github/rules.toml` states them: 1 difference(s), each a finding of this run.";
    assert_eq!(
        first.written("summary.md"),
        Some(format!("{summary}\n- {}\n", behind.out[0]))
    );
    assert_eq!(
        second.written("summary.md"),
        Some(format!("{summary}\n- {}\n", gone.out[0]))
    );
}

/// With the rules in force as the expectation holds them, the run is clean
/// and counts them.
///
/// Scenario: the expectation with the rules said to be in force, and an
/// answer of the five rules that it holds, each with the source that the
/// endpoint adds to a rule.
///
/// Expected behavior:
/// - the committed expectation says once that the rules are not in force;
/// - it exits clean, with no finding: what a rule says of its own source is
///   not read;
/// - its note says that the rules are in force, and counts five.
#[test]
fn with_the_rules_in_force_as_the_expectation_holds_them_the_run_is_clean() {
    let (run, _) = compared(&assert_in_force(), answer(IN_FORCE));

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        run.err,
        [
            "note: The rules for `main` are in force as `.github/rules.toml` states them: GitHub holds 5 rule(s)."
        ]
    );
}

/// Each thing that the expectation holds and the rules do not is a finding
/// at its key's line.
///
/// Scenario: the expectation with the rules said to be in force, and the
/// answer of five rules with one thing changed, in turn: the rule against
/// deletion gone; the rule against a force push gone; the rule of a linear
/// history gone; a pull request allowed to be merged as a merge commit too;
/// the code owners' review asked; and the check required from another
/// app, and under another name.
///
/// Expected behavior:
/// - the committed expectation says once that the rules are not in force;
/// - each change stands once in the answer before it is made;
/// - each gives exactly the one finding beside it, at the line of the key
///   that holds it, with the one fix: the rules brought back, or the
///   expectation changed in a change that says why.
#[test]
fn each_thing_that_the_expectation_holds_and_the_rules_do_not_is_a_finding() {
    let whole = answer(IN_FORCE);
    let changed = |old: &str, new: &str| {
        assert_eq!(whole.matches(old).count(), 1, "{old}");
        whole.replacen(old, new, 1)
    };
    let gone = |named: &str| changed(&format!("  {{\"type\": \"{named}\", {SOURCE}}},\n"), "");
    let unchecked = "No rule for `main` requires the check `ci-ok` as the app 15368 reports it, which `.github/rules.toml` holds.";
    for (answered, line, said) in [
        (
            gone("deletion"),
            26,
            "GitHub holds no rule `deletion` for `main`, and `deletion` in `.github/rules.toml` asks for one.",
        ),
        (
            gone("non_fast_forward"),
            25,
            "GitHub holds no rule `non_fast_forward` for `main`, and `force-push` in `.github/rules.toml` asks for one.",
        ),
        (
            gone("required_linear_history"),
            27,
            "GitHub holds no rule `required_linear_history` for `main`, and `linear-history` in `.github/rules.toml` asks for one.",
        ),
        (
            changed(
                r#""allowed_merge_methods": ["squash"]"#,
                r#""allowed_merge_methods": ["squash", "merge"]"#,
            ),
            16,
            "A pull request into `main` may be merged by `merge` and `squash`, and `merge` in `.github/rules.toml` holds `squash`.",
        ),
        (
            changed(
                r#""require_code_owner_review": false"#,
                r#""require_code_owner_review": true"#,
            ),
            20,
            "A rule `pull_request` for `main` asks the code owners' review, and `code-owners` in `.github/rules.toml` is false.",
        ),
        (
            changed(r#""integration_id": 15368"#, r#""integration_id": 1"#),
            22,
            unchecked,
        ),
        (
            changed(r#""context": "ci-ok""#, r#""context": "ci""#),
            22,
            unchecked,
        ),
    ] {
        let (run, _) = compared(&assert_in_force(), &answered);

        assert_eq!(run.exit, Exit::Findings, "{said}");
        assert_eq!(
            run.out,
            [format!(
                "[drift] .github/rules.toml:{line}: {said} — fix: {FIX}"
            )]
        );
    }
}

/// A rule that the expectation does not name is a finding, and so is each
/// rule that it asks to be absent.
///
/// Scenario: the expectation with the rules said to be in force and the
/// answer of five rules with one rule more, of a type that the expectation
/// does not name; then the expectation changed to allow a force push, with
/// the answer of five rules, which holds the rule against one.
///
/// Expected behavior:
/// - the committed expectation says once that the rules are not in force;
/// - the rule of another type is one finding at the line of `in-force`,
///   whose fix says where to state it and where to teach it;
/// - the rule that the expectation asks to be absent is one finding at its
///   key's line.
#[test]
fn a_rule_that_the_expectation_does_not_name_is_a_finding() {
    let whole = answer(IN_FORCE);
    assert_eq!(whole.matches("\n]").count(), 1);
    let more = whole.replacen("\n]", ",\n  {\"type\": \"required_signatures\"}\n]", 1);
    let looser = assert_in_force();
    assert_eq!(looser.matches("force-push = false\n").count(), 1);
    let looser = looser.replacen("force-push = false\n", "force-push = true\n", 1);

    let (unnamed, _) = compared(&assert_in_force(), &more);
    let (unasked, _) = compared(&looser, whole);

    assert_eq!(
        unnamed.out,
        [
            "[drift] .github/rules.toml:12: GitHub holds a rule `required_signatures` for `main`, which `.github/rules.toml` does not name. — fix: Have the rule taken off; or, where it was added on purpose, state what it holds under `[held]` in `.github/rules.toml` and teach it to the comparison in `tools/xtask/src/ci/drift.rs`, in one change."
        ]
    );
    assert_eq!(
        unasked.out,
        [format!(
            "[drift] .github/rules.toml:25: GitHub holds a rule `non_fast_forward` for `main`, and `force-push` in `.github/rules.toml` asks for none. — fix: {FIX}"
        )]
    );
}

/// A rule `pull_request` that states no ways of merging allows every way.
///
/// Scenario: the expectation with the rules said to be in force, and the
/// answer of five rules whose rule `pull_request` states no
/// `allowed_merge_methods`.
///
/// Expected behavior:
/// - the committed expectation says once that the rules are not in force;
/// - the key stands once in the answer before it is taken out;
/// - one finding at the line of `merge`: a pull request may then be merged
///   by a merge commit, a rebase and a squash, and the expectation holds
///   the squash alone.
#[test]
fn a_rule_that_states_no_ways_of_merging_allows_every_way() {
    let whole = answer(IN_FORCE);
    let stated = r#", "allowed_merge_methods": ["squash"]"#;
    assert_eq!(whole.matches(stated).count(), 1);

    let (run, _) = compared(&assert_in_force(), &whole.replacen(stated, "", 1));

    assert_eq!(
        run.out,
        [format!(
            "[drift] .github/rules.toml:16: A pull request into `main` may be merged by `merge`, `rebase` and `squash`, and `merge` in `.github/rules.toml` holds `squash`. — fix: {FIX}"
        )]
    );
}

/// Where two rules of one type hold the branch, the stricter holds.
///
/// Scenario: the expectation with the rules said to be in force, and the
/// answer of five rules with a second rule `pull_request`, from another set
/// of rules, which allows every way of merging and asks no code owners'
/// review, in turn: after the first, which is as expected; before it, so
/// that the stricter rule is read second; and after it, with the first
/// allowing a merge commit too. Then an expectation that asks the review,
/// beside the second rule before a first that asks it, and the five alone.
///
/// Expected behavior:
/// - the committed expectation says once each that the rules are not in
///   force and that no code owners' review is asked;
/// - with the looser rule beside the expected one, in either order, the run
///   is clean: a pull request may be squashed alone, since one rule allows
///   nothing else, and neither asks the code owners' review;
/// - with both rules allowing a merge commit, it is one finding at the line
///   of `merge`: what every rule allows is what a pull request may do;
/// - with the second of two rules asking the review, that expectation is
///   clean; with none asking it, one finding at the line of `code-owners`.
#[test]
fn where_two_rules_of_one_type_hold_the_branch_the_stricter_holds() {
    let whole = answer(IN_FORCE);
    assert_eq!(whole.matches("\n]").count(), 1);
    let looser = "{\"type\": \"pull_request\", \"parameters\": {\"require_code_owner_review\": false, \"allowed_merge_methods\": [\"merge\", \"squash\", \"rebase\"]}, \"ruleset_source_type\": \"Repository\", \"ruleset_source\": \"a/repository\", \"ruleset_id\": 2}";
    let both = whole.replacen("\n]", &format!(",\n  {looser}\n]"), 1);
    assert_eq!(whole.matches("[\n").count(), 1);
    let stricter_second = whole.replacen("[\n", &format!("[\n  {looser},\n"), 1);
    assert_eq!(
        both.matches(r#""allowed_merge_methods": ["squash"]"#)
            .count(),
        1
    );
    let merged = both.replacen(
        r#""allowed_merge_methods": ["squash"]"#,
        r#""allowed_merge_methods": ["squash", "merge"]"#,
        1,
    );

    assert_eq!(EXPECTED.1.matches("code-owners = false\n").count(), 1);
    let asking = assert_in_force().replacen("code-owners = false\n", "code-owners = true\n", 1);
    let asks = stricter_second.replacen(
        "\"require_code_owner_review\": false, \"require_last",
        "\"require_code_owner_review\": true, \"require_last",
        1,
    );

    let (clean, _) = compared(&assert_in_force(), &both);
    let (second, _) = compared(&assert_in_force(), &stricter_second);
    let (found, _) = compared(&assert_in_force(), &merged);
    let (asked, _) = compared(&asking, &asks);
    let (unasked, _) = compared(&asking, whole);

    assert_eq!((clean.exit, clean.out), (Exit::Clean, Vec::new()));
    assert_eq!((second.exit, second.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        found.out,
        [format!(
            "[drift] .github/rules.toml:16: A pull request into `main` may be merged by `merge` and `squash`, and `merge` in `.github/rules.toml` holds `squash`. — fix: {FIX}"
        )]
    );
    assert_eq!((asked.exit, asked.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        unasked.out,
        [format!(
            "[drift] .github/rules.toml:20: No rule `pull_request` for `main` asks the code owners' review, and `code-owners` in `.github/rules.toml` is true. — fix: {FIX}"
        )]
    );
}

/// An answer that is no list of rules, and files that are not there, are a
/// failed tool, never a pass.
///
/// Scenario: in turn, the answer is the object that the API gives for an
/// error; the answer's file is not there; and the expectation's file is not
/// there.
///
/// Expected behavior:
/// - each exits as a failed tool, with nothing on standard output;
/// - standard error is exactly the one line beside each: the file, whose it
///   is, and why it cannot be read.
#[test]
fn an_answer_that_is_no_list_of_rules_is_a_failed_tool() {
    let fix = "Give `--expected` the repository's expectation and `--answer` what GitHub answered for the branch's rules, unchanged.";
    let args = ["drift", "--expected", EXPECTED.0, "--answer", "rules.json"];
    for (fake, said) in [
        (
            Fake::clean()
                .with_file(EXPECTED.0, EXPECTED.1)
                .with_file("rules.json", r#"{"message":"Not Found"}"#),
            "The file `rules.json`, GitHub's answer, cannot be read. It is no list of rules.",
        ),
        (
            Fake::clean().with_file(EXPECTED.0, EXPECTED.1),
            "The file `rules.json`, GitHub's answer, cannot be read. No such file or directory.",
        ),
        (
            Fake::clean().with_file("rules.json", "[]"),
            "The file `.github/rules.toml`, the expectation, cannot be read. No such file or directory.",
        ),
    ] {
        let run = ask(&args, &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{said}"
        );
        assert_eq!(
            run.err,
            [format!("tool `xtask` failed: {said} — fix: {fix}")],
            "{said}"
        );
    }
}

/// A command line of `drift` that cannot be read is refused.
///
/// Scenario: `drift` with no argument; with no `--answer`; with no
/// `--expected`; with `--answer` twice; and with each argument that it
/// needs and one more, `--stage`, which `plan` takes.
///
/// Expected behavior:
/// - each ends as a failed tool, with nothing on standard output;
/// - the one with no `--answer` says so;
/// - the one with an argument of `plan` says that `drift` takes no such
///   argument.
#[test]
fn a_command_line_of_drift_that_cannot_be_read_is_refused() {
    for args in [
        &["drift"][..],
        &["drift", "--expected", EXPECTED.0],
        &["drift", "--answer", "rules.json"],
        &[
            "drift",
            "--expected",
            EXPECTED.0,
            "--answer",
            "rules.json",
            "--answer",
            "other.json",
        ],
        &[
            "drift",
            "--expected",
            EXPECTED.0,
            "--answer",
            "rules.json",
            "--stage",
            "pr",
        ],
    ] {
        let run = ask(args, &Fake::clean());

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{args:?}"
        );
    }
    let run = ask(&["drift", "--expected", EXPECTED.0], &Fake::clean());

    assert!(
        run.err[0].starts_with(
            "tool `xtask` failed: `drift` needs `--answer`. — fix: Run `cargo xtask plan "
        ),
        "{}",
        run.err[0]
    );
    let run = ask(
        &[
            "drift",
            "--expected",
            EXPECTED.0,
            "--answer",
            "rules.json",
            "--stage",
            "pr",
        ],
        &Fake::clean(),
    );

    assert!(
        run.err[0].starts_with(
            "tool `xtask` failed: `drift` takes no argument `--stage`. — fix: Run `cargo xtask plan "
        ),
        "{}",
        run.err[0]
    );
}
