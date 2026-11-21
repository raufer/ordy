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
/// - against the first, the note names `TEST-005.outcomes`, by its text,
///   and says that it gates;
/// - against the second, it names `OLD-RULE`, no longer read, and
///   `TEST-005.outcomes`, stated by the change, which gates, in the order
///   of the ids;
/// - against the third, there is no such note: no rule differs.
#[test]
fn a_change_that_edits_a_rule_names_each_rule_that_differs_from_the_base_s() {
    let rules = "M\0.perch/rules/tests.yaml\0";
    let stricter = RULE.replace("min: 70", "min: 80");
    let older = RULE.replace("TEST-005.outcomes", "OLD-RULE");
    let commented = format!("# The rules of tests.\n{RULE}");

    assert_eq!(
        edited(&editing(rules, Some(RULE), &stricter)).as_deref(),
        Some("`TEST-005.outcomes` (its text; it gates)")
    );
    assert_eq!(
        edited(&editing(rules, Some(RULE), &older)).as_deref(),
        Some("`OLD-RULE` (no longer read), `TEST-005.outcomes` (stated by the change; it gates)")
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
/// - the first run's note names `TEST-005.outcomes`, by its document, and
///   says that it gates;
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
        Some("`TEST-005.outcomes` (its document; it gates)")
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

/// A rule that gates from a change has a note of its own, and is no
/// finding.
///
/// Scenario: a change edits the rule file beside one file of code, whose
/// test is quiet. The members are four pairs of the rule file now and at
/// the base: the stand-in rule, which gates, where the base states no
/// rule; the same where the base states it as advice; the same where the
/// base states it with another floor, and gating; and the rule as advice
/// now, where the base states none. Each is run in both modes.
///
/// Expected behavior:
/// - each of the first two has one note that the rule gates from this
///   change, which says that it is no finding;
/// - neither of the last two has one;
/// - every run prints nothing on standard output, and exits 0.
#[test]
fn a_rule_that_gates_from_a_change_has_a_note_of_its_own_and_is_no_finding() {
    let gating = "the rule `TEST-005.outcomes` gates from this change: the base does not hold it as a rule that gates. A rule gates on the maintainer's word, which no run reads from the tree, so this is no finding: a reader of the change judges it.";
    let rules = "M\0.perch/rules/tests.yaml\0";
    let advice = RULE.replace("gate: true", "gate: false");
    let stricter = RULE.replace("min: 70", "min: 80");
    let members = [
        (RULE, "", true),
        (RULE, advice.as_str(), true),
        (RULE, stricter.as_str(), false),
        (advice.as_str(), "", false),
    ];
    for (head, base, named) in members {
        for mode in ["report", "enforce"] {
            let far = editing(rules, Some(head), base)
                .later(|fake| fake.with_var("IMPORTA_SEMANTIC", mode));

            let run = ran("semantic", &far);

            let said = notes(&run);
            assert_eq!(said.contains(&gating), named, "{mode} {base}: {said:?}");
            assert_eq!(run.out, Vec::<String>::new(), "{mode} {base}");
            assert_eq!(run.exit, Exit::Clean, "{mode} {base}");
        }
    }
}

/// A rule that the change states or alters is named with whether it gates.
///
/// Scenario: a change edits the rule file beside one file of code. The
/// members are two heads of the rule file against a base that states no
/// rule: the stand-in rule, which gates, and the same rule as advice.
///
/// Expected behavior:
/// - the first note names the rule as stated by the change, and says that
///   it gates;
/// - the second names it as stated by the change, and as advice.
#[test]
fn a_rule_that_the_change_states_or_alters_is_named_with_whether_it_gates() {
    let rules = "M\0.perch/rules/tests.yaml\0";
    let advice = RULE.replace("gate: true", "gate: false");

    assert_eq!(
        edited(&editing(rules, Some(RULE), "")).as_deref(),
        Some("`TEST-005.outcomes` (stated by the change; it gates)")
    );
    assert_eq!(
        edited(&editing(rules, Some(&advice), "")).as_deref(),
        Some("`TEST-005.outcomes` (stated by the change; advice)")
    );
}

/// A change that edits a file that labelled cases name is told to measure
/// again.
///
/// Scenario: the stand-in rule has three labelled cases: two name the
/// test of the file that the change edits, and one names a test of
/// another file, which the tree holds. A second rule, of whole files, has
/// one case, of the edited file. The members are two changes: one that
/// edits that file, and one that edits a page alone.
///
/// Expected behavior:
/// - the first run has one note: the change edits 1 file that labelled
///   cases name, 1 of `LAYER-API` and 2 of `TEST-005.outcomes`, and those
///   rules are to be measured again;
/// - the second run has no such note;
/// - neither run prints a finding for it: each exits 0.
#[test]
fn a_change_that_edits_a_file_that_labelled_cases_name_is_told_to_measure_again() {
    let whole = "- name: LAYER-API\n  where: \"crates/**/*.rs\"\n  each: file\n  min: 70\n  gate: false\n  ensure: A face adapts and never decides.\n";
    let case = |rule: &str, target: &str| {
        format!(
            "[[case]]\nrule = \"{rule}\"\ntarget = \"{target}\"\nexpect = \"quiet\"\nwhy = \"w\"\n\n"
        )
    };
    let cases = [
        case("TEST-005.outcomes", "crates/a/src/lib.rs::planted"),
        case("TEST-005.outcomes", "crates/a/src/lib.rs::planted"),
        case("TEST-005.outcomes", "crates/b/src/lib.rs::other"),
        case("LAYER-API", "crates/a/src/lib.rs"),
    ]
    .concat();
    let told = "the change edits 1 file(s) that labelled cases name, 1 of `LAYER-API` and 2 of `TEST-005.outcomes`: a case measures its rule on the text as it read, so measure each of those rules again, with `cargo xtask semantic --calibrate`.";
    let labelled = |change: &str| {
        Far::on(
            Fake::clean()
                .with_var("PERCH_BASE_URL", ENDPOINT)
                .in_git(change, "")
                .with_file(RULES, &format!("{RULE}{whole}"))
                .with_file("/r/.perch/rules/cases.toml", &cases)
                .with_file(&format!("/r/{PATH}"), HEAD)
                .with_file("/r/crates/b/src/lib.rs", "#[test]\nfn other() {}\n")
                .with_file("/r/docs/page.md", "A page.\n")
                .answering("git ls-tree", exits(0, &format!("{PATH}\0")))
                .answering("git show", exits(0, BASE)),
        )
    };

    let edits = ran("semantic", &labelled(&format!("M\0{PATH}\0")));
    let aside = ran("semantic", &labelled("M\0docs/page.md\0"));

    assert!(notes(&edits).contains(&told), "{:?}", notes(&edits));
    let measured = |note: &&str| note.contains("labelled cases name");
    assert_eq!(notes(&aside).into_iter().find(measured), None);
    assert_eq!((edits.exit, aside.exit), (Exit::Clean, Exit::Clean));
}
