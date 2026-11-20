// SPDX-License-Identifier: MIT OR Apache-2.0
//! The known findings and `KNOWN-001`, each with a case that must fail and a
//! control that passes; `TEST-016`'s are in `weakened.rs`. Each case under
//! `cases/known/` was recorded on a scratch git repository: a branch with its
//! commits, with and without each trailer, run through `verify`. It holds
//! what the run printed, what git, ast-grep and `cargo metadata` answered it,
//! and the files it read; the fake machine answers with them, and the run
//! here must print what the real one printed.
//!
//! No stage of `verify` has findings that the list may hold, so the list and
//! its wrapper are proved on the stage of `known/stand_in.rs`: a case whose
//! first line names the stand-in's stages ran with that stage wrapped among
//! the others, and is replayed the same way.

mod stand_in;

use xtask::changed::{self, Base};
use xtask::context::Context;
use xtask::finding::{Exit, Outcome};
use xtask::known::list::{Covers, Producer, read};
use xtask::known::listed::judge;

use crate::fake::{Answer, Fake, Run, exits, heads, run, tool_lines};

/// A recorded case: the fake machine that answers as the real one did, the
/// arguments the run had, what it printed, and whether it ran the stand-in's
/// stages.
pub(crate) struct Recorded {
    pub(crate) fake: Fake,
    args: String,
    printed: Vec<String>,
    stand_in: bool,
}

impl Recorded {
    /// Runs the case on its fake machine, as the recorded run ran.
    pub(crate) fn run(&self) -> Run {
        if !self.stand_in {
            return run(&self.args, &self.fake);
        }
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = stand_in::verify(&self.fake, &mut out, &mut err);
        let lines = |bytes: Vec<u8>| {
            String::from_utf8_lossy(&bytes)
                .lines()
                .map(str::to_owned)
                .collect()
        };
        Run {
            exit: exit.unwrap_or(Exit::ToolFailed),
            out: lines(out),
            err: lines(err),
        }
    }
}

/// Reads a recorded case. A case is sections, each `=== <title>`, a newline,
/// its body exactly as the run met it, and a newline; `=== end` closes it.
/// The title `$ <command line>` holds what a program answered, its exit on
/// the body's first line, with each NUL written `\0`; any other path is a
/// file the run read. What stands before the first section is the case
/// file's own licence line.
pub(crate) fn recorded(case: &str) -> Recorded {
    let mut found = Recorded {
        fake: Fake::clean(),
        args: String::new(),
        printed: Vec::new(),
        stand_in: false,
    };
    let (_, sections) = case.split_once("=== ").unwrap_or_default();
    for section in sections.split("\n=== ") {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if let Some(header) = title.strip_prefix("case ") {
            found.stand_in = header.contains("the stand-in's stages");
            header
                .split('`')
                .nth(1)
                .and_then(|line| line.strip_prefix("cargo xtask "))
                .unwrap_or_default()
                .clone_into(&mut found.args);
        } else if title == "verify" {
            found.printed = body.lines().map(str::to_owned).collect();
        } else if let Some(command) = title.strip_prefix("$ ") {
            let (code, stdout) = body.split_once('\n').unwrap_or((body, ""));
            let code = code
                .strip_prefix("exit ")
                .and_then(|code| code.parse().ok());
            found.fake = found.fake.answering(
                &command.replace("\\n", "\n"),
                exits(code.unwrap_or(0), &stdout.replace("\\0", "\0")),
            );
        } else if title != "end" {
            found.fake = found.fake.with_file(title, body);
        }
    }
    found
}

/// Runs a recorded case and holds it to what the real run printed, with the
/// exit that earns; returns the start of each line.
pub(crate) fn replayed(case: &str) -> Vec<String> {
    let recorded = recorded(case);

    let run = recorded.run();

    assert_eq!(run.out, recorded.printed);
    let exit = if recorded.printed.is_empty() {
        Exit::Clean
    } else {
        Exit::Findings
    };
    assert_eq!(run.exit, exit);
    heads(&run.out)
}

pub(crate) const NONE: [&str; 0] = [];

/// An entry that the base lacks is `KNOWN-001` without a trailer.
///
/// Scenario: a branch adds two rows to `known.toml`, one of each form, for
/// two findings that the stand-in reports; no commit carries a trailer.
///
/// Expected behavior:
/// - one `KNOWN-001` finding at each row;
/// - neither listed finding is reported.
#[test]
fn an_entry_the_base_lacks_is_known_001_without_a_trailer_and_its_finding_is_not_reported() {
    assert_eq!(
        replayed(include_str!("cases/known/known-new.txt")),
        ["[KNOWN-001] known.toml:10", "[KNOWN-001] known.toml:13"]
    );
}

/// A trailer that names each added entry admits it.
///
/// Scenario: the same branch, whose commit carries a `Known-Finding` trailer
/// for each of the two rows.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_trailer_that_names_each_added_entry_admits_it() {
    assert_eq!(
        replayed(include_str!("cases/known/known-new-named.txt")),
        NONE
    );
}

/// A trailer that names another entry does not admit this one.
///
/// Scenario: the same branch, whose commit carries a trailer for the first
/// row alone.
///
/// Expected behavior:
/// - one `KNOWN-001` finding, at the second row.
#[test]
fn a_trailer_that_names_another_entry_does_not_admit_this_one() {
    assert_eq!(
        replayed(include_str!("cases/known/known-other-named.txt")),
        ["[KNOWN-001] known.toml:13"]
    );
}

/// A finding that the list does not hold is reported.
///
/// Scenario: the base holds the two planted findings and no row; the branch
/// edits one planted file.
///
/// Expected behavior:
/// - both findings of the stand-in are reported.
#[test]
fn an_unlisted_finding_is_reported() {
    assert_eq!(
        replayed(include_str!("cases/known/known-unlisted.txt")),
        [
            "[STRUCT-001] planted/big.rs:11",
            "[TEST-017] planted/tests.rs:8",
        ]
    );
}

/// A listed finding is not reported after an edit elsewhere moves its line.
///
/// Scenario: the base lists both planted findings; the branch adds a line
/// above the planted test, so that its finding moves down by one.
///
/// Expected behavior:
/// - no finding: the key holds the line's text, and no line number.
#[test]
fn a_listed_finding_is_not_reported_after_an_edit_elsewhere_moves_its_line() {
    assert_eq!(replayed(include_str!("cases/known/known-listed.txt")), NONE);
}

/// An entry whose finding is gone is a finding of the list.
///
/// Scenario: the base lists both planted findings; the branch gives the
/// planted test an assertion, so that its finding is gone, and keeps its row.
///
/// Expected behavior:
/// - one `[known]` finding, at the row of the test.
#[test]
fn an_entry_whose_finding_is_gone_is_a_finding_of_the_list() {
    assert_eq!(
        replayed(include_str!("cases/known/known-stale.txt")),
        ["[known] known.toml:13"]
    );
}

/// The same change passes once the stale entry is removed.
///
/// Scenario: the branch gives the planted test an assertion and drops its
/// row from the list.
///
/// Expected behavior:
/// - no finding.
#[test]
fn the_same_change_passes_once_the_stale_entry_is_removed() {
    assert_eq!(
        replayed(include_str!("cases/known/known-stale-removed.txt")),
        NONE
    );
}

/// A raised size is `KNOWN-001` without a trailer.
///
/// Scenario: the base lists the planted file at 12 lines; the branch grows
/// the file to 14 lines and raises its row's size to 14, with no trailer.
///
/// Expected behavior:
/// - one `KNOWN-001` finding, at the row of the file.
#[test]
fn a_raised_size_is_known_001_without_a_trailer() {
    assert_eq!(
        replayed(include_str!("cases/known/known-size-raised.txt")),
        ["[KNOWN-001] known.toml:10"]
    );
}

/// A trailer that names the entry admits its raised size.
///
/// Scenario: the same branch, whose commit carries a trailer for the row.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_trailer_that_names_the_entry_admits_its_raised_size() {
    assert_eq!(
        replayed(include_str!("cases/known/known-size-raised-named.txt")),
        NONE
    );
}

/// A file grown past the size that its entry admits is reported.
///
/// Scenario: the base lists the planted file at 12 lines; the branch grows
/// the file to 14 lines and leaves its row.
///
/// Expected behavior:
/// - the stand-in's finding of the file is reported.
#[test]
fn a_file_grown_past_the_size_its_entry_admits_is_reported() {
    assert_eq!(
        replayed(include_str!("cases/known/known-size-grown.txt")),
        ["[STRUCT-001] planted/big.rs:11"]
    );
}

/// A size above what the file holds must come down.
///
/// Scenario: the base lists the planted file at 12 lines; the branch shrinks
/// the file to 11 lines and leaves its row.
///
/// Expected behavior:
/// - one `[known]` finding, at the row of the file.
#[test]
fn a_size_above_what_the_file_holds_must_come_down() {
    assert_eq!(
        replayed(include_str!("cases/known/known-size-slack.txt")),
        ["[known] known.toml:10"]
    );
}

/// A change to the list's header alone is no finding.
///
/// Scenario: a branch rewords the comment at the top of `known.toml`, run
/// through the stages of `verify` as they stand.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_change_to_the_header_of_the_list_alone_is_no_finding() {
    assert_eq!(replayed(include_str!("cases/known/header-only.txt")), NONE);
}

/// A row added for a lint that no stage produces is `KNOWN-001`, and its
/// table a fault of the list.
///
/// Scenario: the same branch also adds one row, under a lint whose findings
/// no stage of `verify` produces, with no trailer.
///
/// Expected behavior:
/// - one `[known]` finding at the table, since no run could find its entries
///   stale;
/// - one `KNOWN-001` finding at the row, whose fix prints the trailer.
#[test]
fn a_row_added_for_a_lint_that_no_stage_produces_is_known_001_and_its_table_a_fault() {
    let case = include_str!("cases/known/row-unproduced.txt");

    assert_eq!(
        replayed(case),
        ["[known] known.toml:9", "[KNOWN-001] known.toml:10"]
    );
    assert!(recorded(case).run().out.iter().any(|line| line.ends_with(
        "or add the trailer `Known-Finding: STRUCT-001 \"tools/xtask/src/doctor.rs\" <reason>` to a commit of the branch."
    )));
}

/// A trailer admits the added row, and its table stays a fault.
///
/// Scenario: the same branch, whose commit carries the trailer that the fix
/// printed.
///
/// Expected behavior:
/// - the `[known]` finding at the table alone.
#[test]
fn a_trailer_admits_the_added_row_and_its_table_stays_a_fault() {
    assert_eq!(
        replayed(include_str!("cases/known/row-unproduced-named.txt")),
        ["[known] known.toml:9"]
    );
}

/// A stage that covers the crates a change affects, and no more.
const BY_CRATE: Producer = Producer {
    stage: "stand-in",
    lints: &["TEST-017"],
    sized: &[],
    covers: Covers::Crates,
};

/// An entry outside the crates that its stage covered is not judged stale.
///
/// Scenario: the list holds one entry in the tool's crate and one in a
/// folder of no crate; the stage covers the crates that the change affects,
/// reports no finding, and the change touches the tool's crate, and then a
/// file of no crate.
///
/// Expected behavior:
/// - with the tool's crate affected, its entry alone is stale;
/// - with no crate affected, no entry is judged.
#[test]
fn an_entry_outside_the_crates_that_its_stage_covered_is_not_judged_stale() {
    let list = read(
        "[TEST-017]\n\"tools/xtask/src/a.rs: fn kept() {}\" = \"kept\"\n\"planted/b.rs: fn kept() {}\" = \"kept\"\n",
        &[BY_CRATE],
    );
    let stale = |tracked: &str| {
        let fake = Fake::clean().in_git(tracked, "");
        let mut context = Context::load(&fake).expect("the fake answers cargo metadata");
        context.change =
            changed::read(&fake, &context.root, &Base::Default).expect("the fake answers git");
        heads(
            &judge(Outcome::default(), &list, &BY_CRATE, &context, &fake)
                .findings
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<String>>(),
        )
    };

    assert_eq!(
        stale("M\0tools/xtask/src/finding.rs\0"),
        ["[known] known.toml:2"]
    );
    assert_eq!(stale("M\0README.md\0"), NONE);
}

/// Outside a git repository the list's form alone is judged, and the note
/// says so.
///
/// Scenario: the fake machine is outside a git repository, and its list
/// holds a table that the list may never hold.
///
/// Expected behavior:
/// - one `[known]` finding at the table;
/// - the note of `known` says that no entry was compared with a base;
/// - neither `git log` nor ast-grep's scan ran.
#[test]
fn outside_a_git_repository_the_list_s_form_alone_is_judged_and_the_note_says_so() {
    let fake = Fake::clean().with_file("/r/known.toml", "[TEST-016]\n\"a.rs: x\" = \"kept\"\n");

    let run = run("verify --fast", &fake);

    assert_eq!(heads(&run.out), ["[known] known.toml:1"]);
    assert!(run.err.contains(&"note: `known` ran in 0.00 s, with 1 finding(s) and 0 failed tool(s). The changed set is unknown, so it judged the form of `known.toml` alone: no entry was compared with a base, and no test.".to_owned()));
    assert!(!fake.ran("git log") && !fake.ran("--inline-rules"));
}

/// What git 2.50.1 printed on standard error for `git log` over a range
/// whose base it does not hold.
const UNKNOWN_BASE: &str = "fatal: ambiguous argument '0123456789ab..HEAD': unknown revision or path not in the working tree.\nUse '--' to separate paths from revisions, like this:\n'git <command> [<revision>...] -- [<file>...]'\n";

/// A branch whose commits git cannot read is git's failure, and never a pass.
///
/// Scenario: the change touches `known.toml`, and `git log` over the branch
/// exits 128 with git's own message.
///
/// Expected behavior:
/// - the run exits 2;
/// - one line names `git`, quotes its reason, and says what to run.
#[test]
fn a_branch_whose_commits_git_cannot_read_is_git_s_failure_and_never_a_pass() {
    let fake = Fake::clean()
        .in_git("M\0known.toml\0", "")
        .answering(
            "git log",
            Answer::Exits(128, String::new(), UNKNOWN_BASE.to_owned()),
        )
        .with_file("/r/known.toml", "");

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `git` failed: `git log` failed while the branch was read. It printed: fatal: ambiguous argument '0123456789ab..HEAD': unknown revision or path not in the working tree. — fix: Run `git log` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`."
        ]
    );
}

/// A missing ast-grep is its failure, and no test is taken for kept.
///
/// Scenario: the change touches a Rust file that the base holds, and
/// `ast-grep` is not on `PATH`.
///
/// Expected behavior:
/// - the run exits 2;
/// - one line names `ast-grep` and how to install it at its pin.
#[test]
fn a_missing_ast_grep_is_its_failure_and_no_test_is_taken_for_kept() {
    let fake = Fake::clean()
        .in_git("M\0tools/xtask/src/finding.rs\0", "")
        .answering("git ls-tree", exits(0, "tools/xtask/src/finding.rs\0"))
        .answering("ast-grep scan", Answer::Missing);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert!(tool_lines(&run.err).contains(&"tool `ast-grep` failed: The program `ast-grep` was not found on `PATH`. — fix: Install it with `cargo install --locked ast-grep --version 0.51.3`."));
}
