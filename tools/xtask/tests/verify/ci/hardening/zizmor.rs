// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `zizmor`, through `cargo xtask verify` on the fake machine. A
//! case under `cases/zizmor/` holds one planted workflow and what the pinned
//! program printed of it, asked as the stage asks it; the fake machine
//! answers the stage with that report. The program itself runs in no test:
//! `verify` runs it over the committed `.github/`.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, exits, run, tool_lines};

/// What the stage asks the program, whole.
const ASKED: &str = "zizmor --offline --no-config --no-ignores --strict-collection --no-exit-codes --no-progress --color never --format json-v1 .github";

/// Holds that a case recorded the program asked once, as the stage asks it,
/// ending with 0; returns the clean machine with the case on it: the
/// planted workflow as a file of the tree, and what the pinned program
/// printed of it as the program's answer. A case holds the workflow under `=== <its path>`, and under
/// `=== $ <the command line>` the program's exit and its report.
fn assert_recorded_as_asked(case: &str) -> Fake {
    let (_, sections) = case.split_once("=== ").unwrap_or_default();
    let mut fake = Fake::clean();
    let mut answers = 0;
    for section in sections.split("\n=== ") {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if let Some(asked) = title.strip_prefix("$ ") {
            let (ended, report) = body.split_once('\n').unwrap_or((body, ""));
            assert_eq!((asked, ended), (ASKED, "exit 0"));
            fake = fake.answering(asked, exits(0, report));
            answers += 1;
        } else if title != "end" {
            fake = fake.with_file(title, body);
        }
    }
    assert_eq!(answers, 1);
    fake
}

/// What every finding of the stage gives as the end of its fix.
const UNSWITCHED: &str = "No comment and no file of the tree switches this finding off.";

/// An action that no commit pins is a finding of the lint.
///
/// Scenario: a workflow whose one step uses `actions/checkout@v7.0.1`, a
/// tag, on line 16; the program's report of it is the fake machine's answer,
/// and `verify --fast` runs with every stage.
///
/// Expected behavior:
/// - the case recorded the program asked once, as the stage asks it, ending
///   with 0;
/// - it exits with findings;
/// - its one finding is exactly the line below: `zizmor::unpinned-uses` at
///   line 16 of the planted workflow;
/// - the program was asked once, with exactly the words of `ASKED`: offline,
///   with no configuration and no ignore honoured, failing on a workflow
///   that it cannot read, and the folder `.github` last.
#[test]
fn an_action_that_no_commit_pins_is_a_finding_of_the_lint() {
    let fake = assert_recorded_as_asked(include_str!("../../cases/zizmor/unpinned.txt"));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[zizmor::unpinned-uses] .github/workflows/planted.yml:16: Unpinned action reference: action is not pinned to a hash (required by blanket policy). — fix: Mend the workflow as https://docs.zizmor.sh/audits/#unpinned-uses says. {UNSWITCHED}"
        )]
    );
    assert_eq!(fake.lines("zizmor --offline"), [ASKED]);
}

/// `write-all` on a job is a finding of the lint.
///
/// Scenario: a workflow whose one job states `permissions: write-all`, on
/// line 13. This is the one width of permissions that the lint is shown to
/// find: `write-all` at the top of a workflow, and a job's named
/// permissions that are wider than it uses, are held by the workflows'
/// tables, line for line, and by no finding of the lint.
///
/// Expected behavior:
/// - the case recorded the program asked once, as the stage asks it, ending
///   with 0;
/// - it exits with findings;
/// - its one finding is exactly the line below: `zizmor::excessive-permissions`
///   at line 13.
#[test]
fn write_all_on_a_job_is_a_finding_of_the_lint() {
    let fake = assert_recorded_as_asked(include_str!("../../cases/zizmor/wide.txt"));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[zizmor::excessive-permissions] .github/workflows/planted.yml:13: Overly broad permissions: uses write-all permissions. — fix: Mend the workflow as https://docs.zizmor.sh/audits/#excessive-permissions says. {UNSWITCHED}"
        )]
    );
}

/// An expression of the event's text inside a script is a finding of the
/// lint.
///
/// Scenario: a workflow whose one script echoes the pull request's title
/// through an expression, on line 19.
///
/// Expected behavior:
/// - the case recorded the program asked once, as the stage asks it, ending
///   with 0;
/// - it exits with findings;
/// - its one finding is exactly the line below: `zizmor::template-injection`
///   at line 19.
#[test]
fn an_expression_of_the_event_s_text_inside_a_script_is_a_finding_of_the_lint() {
    let fake = assert_recorded_as_asked(include_str!("../../cases/zizmor/injected.txt"));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[zizmor::template-injection] .github/workflows/planted.yml:19: Code injection via template expansion: may expand into attacker-controllable code. — fix: Mend the workflow as https://docs.zizmor.sh/audits/#template-injection says. {UNSWITCHED}"
        )]
    );
}

/// A comment that tells the lint to ignore a finding is not honoured.
///
/// Scenario: the workflow whose step uses a tag, with the program's own
/// comment to ignore that finding at the end of the line; the program, asked
/// to honour no such comment, reports the finding and marks it ignored.
///
/// Expected behavior:
/// - the case recorded the program asked once, as the stage asks it, ending
///   with 0;
/// - it exits with findings;
/// - the finding is there all the same, at line 16.
#[test]
fn a_comment_that_tells_the_lint_to_ignore_a_finding_is_not_honoured() {
    let fake = assert_recorded_as_asked(include_str!("../../cases/zizmor/ignored.txt"));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[zizmor::unpinned-uses] .github/workflows/planted.yml:16: Unpinned action reference: action is not pinned to a hash (required by blanket policy). — fix: Mend the workflow as https://docs.zizmor.sh/audits/#unpinned-uses says. {UNSWITCHED}"
        )]
    );
}

/// A workflow with none of the faults is clean.
///
/// Scenario: the control. A workflow whose action is pinned by a commit,
/// whose job reads the contents alone, and whose script takes the pull
/// request's title through its environment.
///
/// Expected behavior:
/// - the case recorded the program asked once, as the stage asks it, ending
///   with 0;
/// - it exits clean, with no finding.
#[test]
fn a_workflow_with_none_of_the_faults_is_clean() {
    let fake = assert_recorded_as_asked(include_str!("../../cases/zizmor/control.txt"));

    let run = run("verify --fast", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
}

/// The lint runs when a file under `.github/` changes, and not otherwise.
///
/// Scenario: in git, the one changed path is in turn Dependabot's file,
/// under `.github/`, and a document at the top; `verify --fast` runs.
///
/// Expected behavior:
/// - for the file under `.github/` the program is started;
/// - for the document it is not, and the stage's note says that the change
///   touches nothing under `.github/`.
#[test]
fn the_lint_runs_when_a_file_under_github_changes_and_not_otherwise() {
    let touched = Fake::clean().in_git("M\0.github/dependabot.yml\0", "");
    let untouched = Fake::clean().in_git("M\0README.md\0", "");

    run("verify --fast", &touched);
    let passed_over = run("verify --fast", &untouched);

    assert!(touched.ran("zizmor --offline"));
    assert!(!untouched.ran("zizmor --offline"));
    assert!(passed_over.err.contains(
        &"note: `zizmor` did not run. The change touches nothing under `.github/`.".to_owned()
    ));
}

/// A lint that fails, prints no report, or is not there is a failed tool,
/// never a clean run.
///
/// Scenario: `verify --fast` runs with every stage on a machine where the
/// program, in turn: ends with 1 and its own last words, as on a workflow
/// that it cannot read; ends with 0 and prints nothing; and is not found.
///
/// Expected behavior:
/// - each exits as a failed tool, with no finding and one failed tool;
/// - the first names the program's end and its last words;
/// - the second says that the report cannot be read;
/// - the third says that the program was not found, and how to install it
///   at its pin.
#[test]
fn a_lint_that_fails_prints_no_report_or_is_not_there_is_a_failed_tool() {
    let stopped = Answer::Exits(
        1,
        String::new(),
        "fatal: no audit was performed\n".to_owned(),
    );
    let silent = Answer::Exits(0, String::new(), String::new());
    for (answer, opens) in [
        (
            stopped,
            "tool `zizmor` failed: `zizmor` ended with code 1 and reported no finding. It printed: fatal: no audit was performed.",
        ),
        (
            silent,
            "tool `zizmor` failed: `zizmor` printed a report that cannot be read. It is not JSON (",
        ),
        (
            Answer::Missing,
            "tool `zizmor` failed: The program `zizmor` was not found on `PATH`. — fix: Install it with `cargo install --locked zizmor --version 1.32.0`.",
        ),
    ] {
        let fake = Fake::clean().answering("zizmor --offline", answer);

        let run = run("verify --fast", &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{opens}"
        );
        let failed = tool_lines(&run.err);
        assert_eq!(failed.len(), 1, "{opens}");
        assert!(failed[0].starts_with(opens), "{}", failed[0]);
    }
}
