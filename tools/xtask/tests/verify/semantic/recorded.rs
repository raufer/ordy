// SPDX-License-Identifier: MIT OR Apache-2.0
//! Real runs of perch, replayed: each case under `cases/semantic/` holds
//! the files of a view, the command that was run in it, and what perch
//! printed.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, heads};
use crate::semantic::far::{ENDPOINT, Far, ran};

/// The two rules of the recorded view, as a tree states them: with their
/// floors and their gates, and a `where` that covers the sample.
const RULES: &str = "- name: TEST-005.outcomes\n  where: \"sample/**\"\n  each: test\n  min: 70\n  gate: true\n  ensure: >-\n    The comment or docstring of this test has an \"Expected behavior\"\n    list, and every outcome that the list names is checked by an\n    assertion in the test's body. The test breaks this rule when the\n    list names an outcome that no assertion in the body checks, or when\n    the test has no \"Expected behavior\" list at all.\n- name: LANG-X\n  where: \"sample/**\"\n  each: file\n  context: sample/AGENTS.md\n  min: 70\n  gate: true\n  ensure: >-\n    Every name in this file uses the words that the document says its part owns.\n    A name that the document says never to use breaks this rule.\n";

/// What measures the two rules of [`RULES`]: a case of the rule of tests,
/// and the offender of the rule of files, which has no case, planted where
/// it reaches.
const MEASURED: &str = "[[planted]]\npath = \"sample/planted.rs\"\ntext = '''\n// Planted.\n'''\n\n[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"sample/totals.rs::a_total_of_no_lines_is_zero\"\nexpect = \"fire\"\nwhy = \"its list names an outcome that nothing asserts\"\n";

/// The text of the section of `case` whose title opens with `title`, ended
/// with one line break, as the file it was recorded from ends.
fn section(case: &str, title: &str) -> String {
    // A case that holds no such section gives an empty text, which no
    // assertion on a recorded text passes.
    let found = case
        .split("\n=== ")
        .skip(1)
        .find(|section| section.starts_with(title))
        .unwrap_or_default();
    let body = found.split_once('\n').map_or("", |(_, body)| body);
    format!("{}\n", body.trim_end_matches('\n'))
}

// perch: ignore[TEST-005.outcomes] -- every listed outcome is asserted: that the first test, at 14%, is no finding has no assertion of its own, and is asserted by the equality of the two findings' places
/// The view that the tool writes is the view that the recorded run was
/// given, and the recorded answers become the tool's findings.
///
/// Scenario: the case holds a view of one file under a rule of tests and a
/// rule of whole files that sends a document, and what perch printed for
/// it in a real run. A change adds that file to a tree that states the two
/// rules, with a floor of 70 and a gate; the scan is answered with the
/// recorded report, and the run enforces.
///
/// Expected behavior:
/// - the rules that the tool writes into its first view are the recorded
///   view's, byte for byte, and so are the attributes, the file and the
///   document;
/// - the rule of files sends a document and has no labelled case, so it is
///   asked twice more, each time in a view that holds that rule alone:
///   three scans are started;
/// - each command that the tool starts ends with the recorded command, the
///   install's folder in the place of `/p`;
/// - two findings are printed: the file, on line 1, under the rule of
///   files, which the model gave 78%; and the second test, on line 35,
///   under the rule of tests, at 83%;
/// - the first test, at 14%, is no finding;
/// - the exit is 1.
#[test]
fn the_view_that_the_tool_writes_is_the_view_that_the_recorded_run_was_given() {
    let case = include_str!("../cases/semantic/report.txt");
    let command =
        "/p/node_modules/.bin/perch scan sample/totals.rs --filter type=lint --min 0 --all --json";
    let (code, hub) = (
        section(case, "file sample/totals.rs"),
        section(case, "file sample/AGENTS.md"),
    );
    let far = Far::on(
        Fake::clean()
            .with_var("PERCH_BASE_URL", ENDPOINT)
            .with_var("IMPORTA_SEMANTIC", "enforce")
            .in_git("", "sample/totals.rs\0")
            .with_file("/r/.perch/rules/sample.yaml", RULES)
            .with_file("/r/.perch/rules/cases.toml", MEASURED)
            .with_file("/r/sample/totals.rs", &code)
            .with_file("/r/sample/AGENTS.md", &hub)
            .answering("git ls-tree", exits(0, "")),
    )
    .scanning("A sample of two tests.", exits(0, &section(case, command)));

    let run = ran("semantic", &far);

    let views = far.wrote_each(".perch/rules/asked.yaml");
    assert_eq!(
        views.first().map(String::as_str),
        Some(section(case, "file .perch/rules/asked.yaml").as_str())
    );
    let alone = "[{\"context\":\"sample/AGENTS.md\",\"each\":\"file\",\"ensure\":\"Every name in this file uses the words that the document says its part owns. A name that the document says never to use breaks this rule.\",\"gate\":false,\"name\":\"LANG-X\",\"where\":\"sample/totals.rs\"}]\n";
    assert_eq!(
        views.get(1..),
        Some(&[alone.to_owned(), alone.to_owned()][..])
    );
    assert_eq!(
        far.wrote(".gitattributes").as_deref(),
        Some(section(case, "file .gitattributes").as_str())
    );
    assert_eq!(far.wrote("sample/totals.rs"), Some(code));
    assert_eq!(far.wrote("sample/AGENTS.md"), Some(hub));
    let started = far.fake.lines(" scan ");
    assert_eq!(started.len(), 3);
    let folder = far.installs().first().cloned().unwrap_or_default();
    let from_the_install = command.replacen("/p", &folder.to_string_lossy(), 1);
    for line in &started {
        assert!(line.ends_with(&from_the_install), "{line}");
    }
    assert_eq!(
        heads(&run.out),
        [
            "[LANG-X] sample/totals.rs:1",
            "[TEST-005.outcomes] sample/totals.rs:35",
        ]
    );
    assert!(run.out[0].contains("The model is 78% sure that this file breaks the rule"));
    assert!(
        run.out[1]
            .contains("The model is 83% sure that `a_total_of_no_lines_is_zero` breaks the rule")
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// A real run on a planted change is replayed, and prints what it printed.
///
/// Scenario: the case holds a change that a real run of the command
/// judged against the endpoint, under one rule of tests that gates, in
/// report mode: the base's second test of each file, a Rust one and a
/// Python one, names outcomes that nothing asserts; the change adds a test
/// to each whose body asserts what its list does not name, and one more to
/// the Rust file under a dismissal with its reason. The four scans, of
/// each file's text at the head and at the base, are answered with what
/// perch printed.
///
/// Expected behavior:
/// - standard output holds the two lines that the real run printed: the
///   test that the change added to each file, in Rust at 86% and in Python
///   at 86%;
/// - the exit is 0, the real run's;
/// - every note after the first, which names the commit, is the real
///   run's: the test under the dismissal, at 87%; what the scans of the
///   head and of the base cost; the two tests inherited from the base, at
///   90% and at 87%; the rule's counts, asked 9, broken 2, dismissed 1,
///   inherited 2; and that the run reports what the model found.
#[test]
fn a_real_run_on_a_planted_change_is_replayed_and_prints_what_it_printed() {
    let case = include_str!("../cases/semantic/planted.txt");
    let (rust, python) = ("sample/outcomes.rs", "sample/test_outcomes.py");
    let scan = |which: &str, path: &str| {
        let title = format!("{which}: /p/node_modules/.bin/perch scan {path} ");
        exits(0, &section(case, &title))
    };
    let held = |path: &str| {
        (
            format!("git ls-tree -z --name-only 0123456789ab -- {path}"),
            exits(0, &format!("{path}\0")),
        )
    };
    let was = |path: &str| {
        (
            format!("git show 0123456789ab:./{path}"),
            exits(0, &section(case, &format!("base {path}"))),
        )
    };
    let mut fake = Fake::clean()
        .with_var("PERCH_BASE_URL", ENDPOINT)
        .in_git(
            &section(case, "changed").trim_end().replace("\\0", "\0"),
            "",
        )
        .with_file(
            "/r/.perch/rules/tests.yaml",
            &section(case, "file .perch/rules/tests.yaml"),
        );
    for path in [rust, python] {
        let (listed, answer) = held(path);
        let (shown, text) = was(path);
        fake = fake
            .with_file(
                &format!("/r/{path}"),
                &section(case, &format!("file {path}")),
            )
            .answering(&listed, answer)
            .answering(&shown, text);
    }
    // Each scan is known by a text that its file alone holds: the test
    // that the change added, and else the file's own first lines.
    let far = Far::on(fake)
        .scanning(
            "fn a_total_of_two_equal_lines_is_twice_the_line",
            scan("head", rust),
        )
        .scanning(
            "def test_a_total_does_not_depend_on_the_order_of_the_lines",
            scan("head", python),
        )
        .scanning("mod tests {", scan("base", rust))
        .scanning("def total(", scan("base", python));

    let run = ran("semantic", &far);

    let printed: Vec<String> = section(case, "semantic: exit 0")
        .lines()
        .map(str::to_owned)
        .collect();
    let notes: Vec<String> = section(case, "notes")
        .lines()
        .skip(1)
        .map(str::to_owned)
        .collect();
    assert_eq!(printed.len(), 2);
    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(notes.len(), 7);
    assert_eq!(run.err.iter().skip(1).cloned().collect::<Vec<_>>(), notes);
}
