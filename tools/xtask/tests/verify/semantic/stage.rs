// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `semantic-files` of `verify`: what is judged of the rule files
//! and of their cases with no far side, where nobody runs the command.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, heads, run};
use crate::semantic::far::{Far, PATH, RULE, ran};

/// The file that the stand-in case points into: two tests.
const SAMPLE: &str = "// The sample.\n\n#[test]\nfn honest() {}\n\n#[test]\nfn hollow() {}\n";

/// One case of the stand-in rule, on line 1, which names a test that the
/// sample does not open.
const STALE: &str = "[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"crates/a/src/lib.rs::absent\"\nexpect = \"fire\"\nwhy = \"its list names an outcome that nothing asserts\"\n";

/// The machine in git whose change is `change`, as git names it, which
/// tracks the sample alone, with the stand-in rule over a folder that is
/// not there and the stale case.
fn faulty(change: &str) -> Fake {
    Fake::clean()
        .in_git(change, "")
        .answering("git ls-files -z --cached", exits(0, &format!("{PATH}\0")))
        .with_file(
            "/r/.perch/rules/tests.yaml",
            &RULE.replace("crates/**/*.rs", "crates/nowhere/**/*.rs"),
        )
        .with_file("/r/.perch/rules/cases.toml", STALE)
        .with_file(&format!("/r/{PATH}"), SAMPLE)
}

/// The note of the stage in what a run printed on standard error.
fn noted(err: &[String]) -> Option<&str> {
    let notes = err.iter().filter_map(|line| line.strip_prefix("note: "));
    notes
        .into_iter()
        .find(|note| note.starts_with("`semantic-files` "))
}

// perch: ignore[TEST-005.outcomes] -- every listed outcome is asserted: that `verify` starts none of the three programs is one assertion in a loop over their names, and the count of the stage's note is asserted on the line that the test picks out
/// The stage gives what the command gives with no far side, and starts
/// nothing of perch.
///
/// Scenario: a change edits a rule file. The tree's one rule covers no
/// tracked file, and its one labelled case names a test that its file
/// does not open. `verify --fast` runs, and then the command, on the same
/// tree, with no endpoint named.
///
/// Expected behavior:
/// - `verify` prints two findings of `semantic`: at the case's line, and
///   at the line of the rule's `where`;
/// - its exit is 1, and the note of the stage `semantic-files` counts the
///   two;
/// - the command prints the same two lines;
/// - `verify` starts neither npm, nor Node, nor perch.
#[test]
fn the_stage_gives_what_the_command_gives_with_no_far_side() {
    let fake = faulty("M\0.perch/rules/tests.yaml\0");

    let verified = run("verify --fast", &fake);

    assert_eq!(
        heads(&verified.out),
        [
            "[semantic] .perch/rules/cases.toml:1",
            "[semantic] .perch/rules/tests.yaml:2",
        ]
    );
    assert_eq!(verified.exit, Exit::Findings);
    let note = noted(&verified.err).unwrap_or_default();
    assert!(
        note.ends_with("with 2 finding(s) and 0 failed tool(s)."),
        "{note}"
    );
    for program in ["npm ", "node ", "perch"] {
        assert_eq!(fake.lines(program), Vec::<String>::new(), "{program}");
    }
    let asked = ran("semantic", &Far::on(faulty("M\0.perch/rules/tests.yaml\0")));
    assert_eq!(asked.out, verified.out);
}

/// The stage runs for every change, and not when nothing changed.
///
/// Scenario: the tree holds the same two faults. The members are three
/// runs of `verify --fast`: a change that edits the sample alone, nothing
/// under `.perch/`; the same change under `--all`; and no change at all.
///
/// Expected behavior:
/// - the first runs the stage, and prints the two findings: a change that
///   touches no rule file is held to them all the same;
/// - the second prints the same two;
/// - the third does not run the stage, and its note says that nothing
///   changed; it prints no finding.
#[test]
fn the_stage_runs_for_every_change_and_not_when_nothing_changed() {
    let change = format!("M\0{PATH}\0");
    let found = [
        "[semantic] .perch/rules/cases.toml:1",
        "[semantic] .perch/rules/tests.yaml:2",
    ];

    let by_change = run("verify --fast", &faulty(&change));
    let whole = run("verify --fast --all", &faulty(&change));
    let unchanged = run("verify --fast", &faulty(""));

    assert_eq!(heads(&by_change.out), found);
    assert_eq!(heads(&whole.out), found);
    let skipped = noted(&unchanged.err).unwrap_or_default();
    assert!(
        skipped.starts_with("`semantic-files` did not run. Nothing changed against "),
        "{skipped}"
    );
    assert_eq!(heads(&unchanged.out), Vec::<String>::new());
}

/// A rule of whole files over the Rust files of `crates/`, which sends the
/// hub at `crates/AGENTS.md`, on line 1 of its file.
const SPOKEN: &str = "- name: LANG-001.crates\n  where: \"crates/**/*.rs\"\n  each: file\n  context: crates/AGENTS.md\n  min: 70\n  gate: false\n  ensure: No name of this file says a word that its part never says.\n";

/// The machine in git, which tracks the sample alone and holds a hub of
/// `crates/` that states a language, with `rules` in force and `cases` as
/// the file of the cases; none for no such file.
fn measured_by(rules: &str, cases: Option<&str>) -> Fake {
    let fake = Fake::clean()
        .in_git("M\0docs/page.md\0", "")
        .answering("git ls-files -z --cached", exits(0, &format!("{PATH}\0")))
        .with_file("/r/.perch/rules/tests.yaml", rules)
        .with_file(
            "/r/crates/AGENTS.md",
            "The crates.\n\n## Language\n\nOwns: crate.\n",
        )
        .with_file("/r/docs/page.md", "A page.\n")
        .with_file(&format!("/r/{PATH}"), SAMPLE);
    match cases {
        Some(cases) => fake.with_file("/r/.perch/rules/cases.toml", cases),
        None => fake,
    }
}

/// A rule that nothing measures is a finding of the stage.
///
/// Scenario: a change edits a page that no rule covers, and `verify --fast`
/// runs. The members are six trees. In three, the stand-in rule, of tests,
/// is in force: with no file of cases; with an empty one; and with one
/// case of it. In three, a rule of whole files that sends a hub is in
/// force: with no file of cases; with a text planted where no rule
/// reaches; and with a text planted where the rule reaches, its offender.
///
/// Expected behavior:
/// - the first two print one finding of `semantic` at the rule's line,
///   that the rule has no labelled case;
/// - the fourth and the fifth print one at the rule's line, that the rule
///   has no labelled case and no planted text stands where it reaches;
/// - the third and the sixth print nothing;
/// - the exit is 1 where a finding is printed, and 0 where none is.
#[test]
fn a_rule_that_nothing_measures_is_a_finding_of_the_stage() {
    let uncased = "[semantic] .perch/rules/tests.yaml:1: The rule `TEST-005.outcomes` has no labelled case. — fix: Add a case that must fire and exemplars that must stay quiet to `.perch/rules/cases.toml`.";
    let bare = "[semantic] .perch/rules/tests.yaml:1: The rule `LANG-001.crates` has no labelled case, and no planted text stands where it reaches, so nothing measures that it fires. — fix: Plant an offender of the rule in `.perch/rules/cases.toml`, at a path that the rule covers.";
    let case = STALE.replace("::absent", "::hollow");
    let planted =
        |path: &str| format!("[[planted]]\npath = \"{path}\"\ntext = '''\n// Planted.\n'''\n");
    let (aside, reached) = (
        planted("docs/planted.rs"),
        planted("crates/a/src/planted.rs"),
    );
    let members = [
        (RULE, None, Some(uncased)),
        (RULE, Some(""), Some(uncased)),
        (RULE, Some(case.as_str()), None),
        (SPOKEN, None, Some(bare)),
        (SPOKEN, Some(aside.as_str()), Some(bare)),
        (SPOKEN, Some(reached.as_str()), None),
    ];
    for (rules, cases, found) in members {
        let verified = run("verify --fast", &measured_by(rules, cases));

        let printed: Vec<&str> = found.into_iter().collect();
        let exit = if found.is_some() {
            Exit::Findings
        } else {
            Exit::Clean
        };
        assert_eq!(verified.out, printed, "{rules} {cases:?}");
        assert_eq!(verified.exit, exit, "{rules} {cases:?}");
    }
}
