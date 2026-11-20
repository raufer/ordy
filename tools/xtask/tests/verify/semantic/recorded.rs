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
/// - the rules that the tool writes into its view are the recorded view's,
///   byte for byte, and so are the file and the document;
/// - the command that the tool starts ends with the recorded command;
/// - two findings are printed: the file, on line 1, under the rule of
///   files, which the model gave 73%; and the second test, on line 35,
///   under the rule of tests, at 85%;
/// - the first test, at 13%, is no finding;
/// - the exit is 1.
#[test]
fn the_view_that_the_tool_writes_is_the_view_that_the_recorded_run_was_given() {
    let case = include_str!("../cases/semantic/report.txt");
    let command = "npx --yes @lakeday/perch@0.5.2 scan sample/totals.rs --filter type=lint --min 0 --all --json";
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
            .with_file("/r/sample/totals.rs", &code)
            .with_file("/r/sample/AGENTS.md", &hub)
            .answering("git ls-tree", exits(0, "")),
    )
    .scanning("A sample of two tests.", exits(0, &section(case, command)));

    let run = ran("semantic", &far);

    assert_eq!(
        far.wrote(".perch/rules/asked.yaml").as_deref(),
        Some(section(case, "file .perch/rules/asked.yaml").as_str())
    );
    assert_eq!(far.wrote("sample/totals.rs"), Some(code));
    assert_eq!(far.wrote("sample/AGENTS.md"), Some(hub));
    let started = far.fake.lines(" scan ");
    assert_eq!(started.len(), 1);
    assert!(started[0].ends_with(command), "{}", started[0]);
    assert_eq!(
        heads(&run.out),
        [
            "[LANG-X] sample/totals.rs:1",
            "[TEST-005.outcomes] sample/totals.rs:35",
        ]
    );
    assert!(run.out[0].contains("The model is 73% sure that this file breaks the rule"));
    assert!(
        run.out[1]
            .contains("The model is 85% sure that `a_total_of_no_lines_is_zero` breaks the rule")
    );
    assert_eq!(run.exit, Exit::Findings);
}
