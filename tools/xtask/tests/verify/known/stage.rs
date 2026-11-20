// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `known` and the list's wrapper where no recorded run reaches:
//! what is judged outside git, in a repository with no commit and on a base
//! of `HEAD`; a tool that fails; which files are read, and what git and
//! ast-grep are asked for them.

use xtask::changed::{self, Base};
use xtask::context::Context;
use xtask::finding::{Exit, Finding, Outcome, ToolFailure};
use xtask::known::list::{Covers, Producer, read};
use xtask::known::listed::judge;

use super::stand_in::Asked;
use super::{NONE, recorded, stand_in, stand_in_run};
use crate::fake::{Answer, Fake, exits, heads, run, tool_lines};

/// A stage that covers the crates a change affects, and no more.
const BY_CRATE: Producer = Producer {
    stage: "stand-in",
    lints: &["TEST-017"],
    sized: &[],
    covers: Covers::Crates,
};

/// An entry outside the crates that its stage covered is not judged stale.
///
/// Scenario: the list holds one entry in the tool's crate, one in a folder
/// of no crate, and one in a folder whose name only opens with the crate's;
/// the stage covers the crates that the change affects, reports no finding,
/// and the change touches the tool's crate, and then a file of no crate.
///
/// Expected behavior:
/// - with the tool's crate affected, its entry alone is stale;
/// - with no crate affected, no entry is judged.
#[test]
fn an_entry_outside_the_crates_that_its_stage_covered_is_not_judged_stale() {
    let list = read(
        "[TEST-017]\n\"tools/xtask/src/a.rs: fn kept() {}\" = \"kept\"\n\"planted/b.rs: fn kept() {}\" = \"kept\"\n\"tools/xtask-more/src/a.rs: fn kept() {}\" = \"kept\"\n",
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

/// A stage whose tool failed, or whose own inputs are at fault, judges no
/// entry stale.
///
/// Scenario: the list holds one entry whose finding the stage does not
/// report; the stage's outcome is clean, then holds a failed tool, then a
/// finding under the stage's own name.
///
/// Expected behavior:
/// - after a clean run the entry is stale;
/// - after a failed tool, and after a fault of the stage's inputs, it is not
///   judged.
#[test]
fn a_stage_whose_tool_failed_or_whose_inputs_are_at_fault_judges_no_entry_stale() {
    let producer = stand_in::ROSTER[0];
    let list = read(
        "[TEST-017]\n\"planted/a.rs: fn kept() {}\" = \"kept\"\n",
        &stand_in::ROSTER,
    );
    let fake = Fake::clean();
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let known = |outcome: Outcome| {
        judge(outcome, &list, &producer, &context, &fake)
            .findings
            .iter()
            .filter(|found| found.lint == "known")
            .count()
    };

    assert_eq!(known(Outcome::default()), 1);
    assert_eq!(
        known(Outcome::failed(ToolFailure::new(
            "ast-grep",
            "it did not start",
            "install it"
        ))),
        0
    );
    assert_eq!(
        known(Outcome::found(vec![Finding::new(
            "stand-in",
            "planted/a.rs",
            1,
            "the file cannot be read",
            "make it readable"
        )])),
        0
    );
}

/// The trailers are read by git's own parser, over the commits of the branch
/// alone.
///
/// Scenario: the change touches `known.toml`, measured from the commit
/// `0123456789ab`.
///
/// Expected behavior:
/// - one `git log`, whose format is git's `%(trailers)` with the two keys,
///   unfolded, and whose range is the base to `HEAD`.
#[test]
fn the_trailers_are_read_by_git_s_own_parser_over_the_commits_of_the_branch_alone() {
    let fake = Fake::clean()
        .in_git("M\0known.toml\0", "")
        .with_file("/r/known.toml", "");

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("git log"),
        [
            "git log --format=%(trailers:key=Known-Finding,key=Test-Change,unfold) 0123456789ab..HEAD"
        ]
    );
}

/// One match of the facts' rule for a test, as ast-grep prints it, cut to
/// what the tool reads.
fn a_test_at(file: &str, name: &str) -> String {
    format!(
        r#"{{"file":"{file}","metaVariables":{{"single":{{"NAME":{{"text":"{name}"}}}}}},"range":{{"byteOffset":{{"end":40,"start":10}},"start":{{"line":2}}}},"ruleId":"rust-test"}}"#
    )
}

/// Only the Rust files that the change touches are read, each in the base
/// when the base holds it, and a deleted file is every test in it removed.
///
/// Scenario: the change edits one Rust file, adds one, deletes one whose
/// base holds a test, and edits a file that is not Rust.
///
/// Expected behavior:
/// - git is asked for the three Rust files alone, and shows the two that the
///   base holds;
/// - ast-grep reads the base's copy of those two, and the change's copy of
///   the two files that still exist;
/// - the test of the deleted file is one `TEST-016` finding.
#[test]
fn only_the_rust_files_the_change_touches_are_read_and_a_deleted_file_loses_its_tests() {
    let gone = "/r/target/xtask/known/base/tools/xtask/src/gone.rs";
    let fake = Fake::clean()
        .in_git(
            "M\0README.md\0A\0tools/xtask/src/added.rs\0M\0tools/xtask/src/finding.rs\0D\0tools/xtask/src/gone.rs\0",
            "",
        )
        .answering(
            "git ls-tree",
            exits(
                0,
                "tools/xtask/src/finding.rs\0tools/xtask/src/gone.rs\0",
            ),
        )
        .answering("ast-grep scan", exits(0, &a_test_at(gone, "works")));

    let run = run("verify --fast", &fake);

    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/gone.rs:1"]);
    assert_eq!(
        fake.lines("git ls-tree"),
        [
            "git ls-tree -z --name-only 0123456789ab -- tools/xtask/src/added.rs tools/xtask/src/finding.rs tools/xtask/src/gone.rs"
        ]
    );
    assert_eq!(
        fake.lines("git show"),
        [
            "git show 0123456789ab:./tools/xtask/src/finding.rs",
            "git show 0123456789ab:./tools/xtask/src/gone.rs",
        ]
    );
    let scans = fake.lines("ast-grep scan");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(
        "--json=stream /r/target/xtask/known/base/tools/xtask/src/finding.rs /r/target/xtask/known/base/tools/xtask/src/gone.rs tools/xtask/src/added.rs tools/xtask/src/finding.rs"
    ));
}

/// A test moved to another file is a removal where it was.
///
/// Scenario: the change edits two Rust files that the base holds; the base's
/// copy of the first holds a test named `works`, and in the change the second
/// holds a test of that name and the first holds none.
///
/// Expected behavior:
/// - one `TEST-016` finding, at the first file.
#[test]
fn a_test_moved_to_another_file_is_a_removal_where_it_was() {
    let scan = format!(
        "{}\n{}\n",
        a_test_at("/r/target/xtask/known/base/tools/xtask/src/a.rs", "works"),
        a_test_at("tools/xtask/src/b.rs", "works")
    );
    let fake = Fake::clean()
        .in_git("M\0tools/xtask/src/a.rs\0M\0tools/xtask/src/b.rs\0", "")
        .answering(
            "git ls-tree",
            exits(0, "tools/xtask/src/a.rs\0tools/xtask/src/b.rs\0"),
        )
        .answering("ast-grep scan", exits(0, &scan));

    let run = run("verify --fast", &fake);

    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/a.rs:1"]);
}

/// A change that adds files alone reads no test.
///
/// Scenario: the change adds one Rust file, which the base does not hold.
///
/// Expected behavior:
/// - the run is clean;
/// - no file is shown at the base, and ast-grep does not run.
#[test]
fn a_change_that_adds_files_alone_reads_no_test() {
    let fake = Fake::clean()
        .in_git("A\0tools/xtask/src/added.rs\0", "")
        .answering("git ls-tree", exits(0, ""));

    let run = run("verify --fast", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::<String>::new()));
    assert!(!fake.ran("git show") && !fake.ran("ast-grep scan"));
}

/// An ast-grep that fails is its failure, and no test is taken for kept.
///
/// Scenario: the change touches a Rust file that the base holds, and
/// ast-grep's scan exits 2 with an error on standard error.
///
/// Expected behavior:
/// - the run exits 2;
/// - one line names `ast-grep`, its exit and what it printed.
#[test]
fn an_ast_grep_that_fails_is_its_failure_and_no_test_is_taken_for_kept() {
    let fake = Fake::clean()
        .in_git("M\0tools/xtask/src/finding.rs\0", "")
        .answering("git ls-tree", exits(0, "tools/xtask/src/finding.rs\0"))
        .answering(
            "ast-grep scan",
            Answer::Exits(2, String::new(), "Error: Cannot parse rule\n".to_owned()),
        );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(tool_lines(&run.err).len(), 1);
    assert!(tool_lines(&run.err)[0].starts_with(
        "tool `ast-grep` failed: `ast-grep scan` ended with code 2 and reported no finding. It printed: Error: Cannot parse rule"
    ));
}

/// The stand-in's list with one row, and the planted file it lists.
fn listed_on(fake: Fake) -> Fake {
    let big = "// a line\n".repeat(22);
    fake.with_file(
        "/r/known.toml",
        "[STRUCT-001]\n\"planted/big.rs\" = { size = 22, reason = \"kept\" }\n",
    )
    .with_file("/r/planted/big.rs", &big)
}

/// In a repository with no commit every entry counts as added, and no
/// trailer can admit one.
///
/// Scenario: git knows no commit; the files it would track are the list,
/// with one row, and the planted file that the row lists.
///
/// Expected behavior:
/// - one `KNOWN-001` finding at the row;
/// - the note of `known` says that the repository holds no commit;
/// - no `git log` runs, and nothing is shown at a base.
#[test]
fn in_a_repository_with_no_commit_every_entry_counts_as_added_and_the_note_says_so() {
    let fake = listed_on(
        Fake::clean()
            .answering("git rev-parse --show-toplevel", exits(0, "/r\n"))
            .answering("git rev-parse --verify", exits(1, ""))
            .answering("git ls-files", exits(0, "known.toml\0planted/big.rs\0")),
    );

    let run = stand_in_run(&fake, Asked::Changed);

    assert_eq!(heads(&run.out), ["[KNOWN-001] known.toml:2"]);
    assert!(run.err.iter().any(|note| note.ends_with(
        "The repository holds no commit, so every entry counts as added, and no trailer can admit one."
    )));
    assert!(!fake.ran("git log") && !fake.ran("git show"));
}

/// A list that the base does not hold counts every entry as added.
///
/// Scenario: the change adds `known.toml`, with one row, and the base holds
/// no such file.
///
/// Expected behavior:
/// - one `KNOWN-001` finding at the row;
/// - nothing is shown at the base.
#[test]
fn a_list_that_the_base_does_not_hold_counts_every_entry_as_added() {
    let fake = listed_on(
        Fake::clean()
            .in_git("A\0known.toml\0", "")
            .answering("git ls-tree", exits(0, "")),
    );

    let run = stand_in_run(&fake, Asked::Changed);

    assert_eq!(heads(&run.out), ["[KNOWN-001] known.toml:2"]);
    assert!(!fake.ran("git show"));
}

/// On a base of `HEAD` the note says that the branch holds no commit of its
/// own.
///
/// Scenario: neither `origin/main` nor `main` names a commit, so the change
/// is measured from `HEAD`; it touches `known.toml`.
///
/// Expected behavior:
/// - the run is clean;
/// - the note of `known` says that the base is `HEAD`.
#[test]
fn on_a_base_of_head_the_note_says_that_the_branch_holds_no_commit_of_its_own() {
    let fake = Fake::clean()
        .in_git("M\0known.toml\0", "")
        .answering("quiet main", exits(1, ""))
        .answering("quiet HEAD", exits(0, "0123456789abcdef0123\n"))
        .with_file("/r/known.toml", "");

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(run.err.iter().any(|note| note.ends_with(
        "The base is `HEAD`, so the branch holds no commit of its own and no trailer was read."
    )));
}

/// The first note of a run that `--all` asked for, on the fake machine's
/// one commit and the count of paths given.
fn asked_for_all(paths: usize) -> String {
    format!(
        "note: `--all` asks for every stage over the whole workspace; the change against `main`, from `0123456789ab`, holds {paths} path(s), which the stages that judge a change against its base read. Every stage runs."
    )
}

/// Under `--all` a removed test is still `TEST-016`.
///
/// Scenario: the recorded branch that deletes one test, judged by `verify
/// --fast --all --base main`, so that the changed set is unknown to the
/// stages and the change against the base is kept beside it.
///
/// Expected behavior:
/// - the run says that `--all` asked for every stage;
/// - the one `TEST-016` finding of the same branch without `--all`.
#[test]
fn under_all_a_removed_test_is_still_test_016() {
    let recorded = recorded(include_str!("../cases/known/test-removed.txt"));

    let run = run("verify --fast --all --base main", &recorded.fake);

    assert!(
        run.err
            .first()
            .is_some_and(|note| note.starts_with("note: `--all` asks for every stage"))
    );
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// Under `--all` a row added to the list is still `KNOWN-001`.
///
/// Scenario: the recorded branch that adds two rows with no trailer, judged
/// by the stand-in's stages as `verify --fast --all` runs its own.
///
/// Expected behavior:
/// - one `KNOWN-001` finding at each row, as without `--all`;
/// - the stand-in's note does not say that the list made it run over the
///   whole workspace: it ran so already.
#[test]
fn under_all_a_row_added_to_the_list_is_still_known_001() {
    let recorded = recorded(include_str!("../cases/known/known-new.txt"));

    let run = stand_in_run(&recorded.fake, Asked::All);

    assert_eq!(
        heads(&run.out),
        ["[KNOWN-001] known.toml:10", "[KNOWN-001] known.toml:13"]
    );
    assert!(run.err.contains(
        &"note: `stand-in` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).".to_owned()
    ));
}

/// A run over the whole workspace judges the list's form, whatever changed.
///
/// Scenario: `README.md` is the one changed path, the list holds a table
/// that it may never hold, and `verify --fast --all --base main` runs.
///
/// Expected behavior:
/// - the run says that `--all` asked for every stage, with the change's one
///   path;
/// - `known` runs, and its one finding is the table's.
#[test]
fn a_run_over_the_whole_workspace_judges_the_list_s_form_whatever_changed() {
    let fake = Fake::clean()
        .in_git("M\0README.md\0", "")
        .with_file("/r/known.toml", "[TEST-016]\n\"a.rs: x\" = \"kept\"\n");

    let run = run("verify --fast --all --base main", &fake);

    assert_eq!(run.err.first(), Some(&asked_for_all(1)));
    assert_eq!(heads(&run.out), ["[known] known.toml:1"]);
    assert!(
        run.err
            .iter()
            .all(|note| !note.contains("`known` did not run"))
    );
}
