// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change that edits the rules is told so: the base is asked under the
//! rules as the head states them, so only a reader judges such a change.

use xtask::finding::Exit;

use crate::fake::{Fake, exits};
use crate::semantic::far::{BASE, ENDPOINT, Far, HEAD, PATH, RULE, RULES, notes, ran};

/// What opens the note.
const OPENS: &str = "the change edits the rules: ";

/// What closes the note.
const CLOSES: &str = ". The base is asked under the rules as they read now, so no run judges a rule that its own change weakens or switches off: read the change to `.perch/` and to each rule's document for that.";

/// The machine whose change edits [`PATH`] and the paths `more`, each given
/// as git names it, with the rule file `head` now and `base` at the base.
fn editing(more: &str, head: Option<&str>, base: &str) -> Far {
    let fake = Fake::clean()
        .with_var("PERCH_BASE_URL", ENDPOINT)
        .in_git(&format!("M\0{PATH}\0{more}"), "")
        .with_file(&format!("/r/{PATH}"), HEAD)
        .answering("git ls-tree", exits(0, &format!("{PATH}\0")))
        .answering("git show", exits(0, BASE))
        .answering("-- .perch/rules/", exits(0, ".perch/rules/tests.yaml\0"))
        .answering(":./.perch/rules/tests.yaml", exits(0, base));
    Far::on(match head {
        Some(head) => fake.with_file(RULES, head),
        None => fake,
    })
}

/// The note of a run about the rules that its change edits, without what
/// opens and closes it.
fn edited(far: &Far) -> Option<String> {
    let run = ran("semantic", far);
    let named = notes(&run).into_iter().find_map(|note| {
        note.strip_prefix(OPENS)
            .and_then(|rest| rest.strip_suffix(CLOSES))
    });
    named.map(str::to_owned)
}

/// A change that edits a rule names each rule that differs from the
/// base's.
///
/// Scenario: a change edits the rule file beside one file of code. The
/// members are three bases of the rule file: one that states the stand-in
/// rule with a floor of 80, where the head states 70; one that states
/// another rule, `OLD-RULE`, and not the stand-in rule; and one that is
/// the head's rule file, word for word, with a comment above it.
///
/// Expected behavior:
/// - against the first, the note names `TEST-005.outcomes`, by its text;
/// - against the second, it names `OLD-RULE`, no longer read, and
///   `TEST-005.outcomes`, stated by the change, in the order of the ids;
/// - against the third, there is no such note: no rule differs.
#[test]
fn a_change_that_edits_a_rule_names_each_rule_that_differs_from_the_base_s() {
    let rules = "M\0.perch/rules/tests.yaml\0";
    let stricter = RULE.replace("min: 70", "min: 80");
    let older = RULE.replace("TEST-005.outcomes", "OLD-RULE");
    let commented = format!("# The rules of tests.\n{RULE}");

    assert_eq!(
        edited(&editing(rules, Some(RULE), &stricter)).as_deref(),
        Some("`TEST-005.outcomes` (its text)")
    );
    assert_eq!(
        edited(&editing(rules, Some(RULE), &older)).as_deref(),
        Some("`OLD-RULE` (no longer read), `TEST-005.outcomes` (stated by the change)")
    );
    assert_eq!(edited(&editing(rules, Some(RULE), &commented)), None);
}

/// A change that edits a rule's document names the rule.
///
/// Scenario: the stand-in rule sends the nearest `AGENTS.md`; a change
/// edits the one at `crates/` beside one file of code, and touches nothing
/// under `.perch/`. A second change edits the file of code alone.
///
/// Expected behavior:
/// - the first run's note names `TEST-005.outcomes`, by its document;
/// - the base's rule files are not read for it;
/// - the second run has no such note.
#[test]
fn a_change_that_edits_a_rule_s_document_names_the_rule() {
    let rule = RULE.replace("  each: test\n", "  each: test\n  context: AGENTS.md\n");
    let hub = |far: Far| far.later(|fake| fake.with_file("/r/crates/AGENTS.md", "The crates.\n"));
    let with_document = hub(editing("M\0crates/AGENTS.md\0", Some(&rule), &rule));
    let code_alone = hub(editing("", Some(&rule), &rule));

    assert_eq!(
        edited(&with_document).as_deref(),
        Some("`TEST-005.outcomes` (its document)")
    );
    let listings = with_document.fake.lines("git ls-tree");
    assert!(
        listings
            .iter()
            .all(|line| !line.ends_with("-- .perch/rules/")),
        "{listings:?}"
    );
    assert_eq!(edited(&code_alone), None);
}

/// A change that removes every rule is told which rules it switched off.
///
/// Scenario: a change deletes the one rule file, which states the stand-in
/// rule at the base, and edits one file of code.
///
/// Expected behavior:
/// - the note names `TEST-005.outcomes`, no longer read;
/// - a second note says that no rule is in force;
/// - nothing is asked, and the exit is 0: the note is all that says so.
#[test]
fn a_change_that_removes_every_rule_is_told_which_rules_it_switched_off() {
    let far = editing("D\0.perch/rules/tests.yaml\0", None, RULE);

    let run = ran("semantic", &far);

    let said = notes(&run);
    assert!(
        said.contains(&format!("{OPENS}`TEST-005.outcomes` (no longer read){CLOSES}").as_str()),
        "{said:?}"
    );
    assert!(
        said.contains(&"no rule is in force: `.perch/rules/` holds none, so nothing is asked."),
        "{said:?}"
    );
    assert_eq!((far.scans(), run.exit), (0, Exit::Clean));
}
