// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-011`, end to end: a branch of a scratch repository that removes
//! and moves files, replayed beside a control whose commit answers for each
//! hub, and what the stage does where git gives no answer.

use xtask::finding::Exit;

use super::recorded::{replayed, said};
use crate::fake::{Answer, Fake, heads, run, tool_lines};

/// What mends a hub that the change does not bring, up to the trailer.
const FIX: &str = "Read the hub against the change and commit what it must say now; or, where it says nothing that the change makes false, add the trailer";

/// GUIDE-011: a change that removes a page and moves another brings the hub nearest above each place, old and new.
///
/// Scenario: a stand-in workspace in a git repository whose one commit holds two pages of `formats` and a file under its `tests` folder. Against it, the change removes one page, moves the other to `cli`, removes the file of the tests, and brings no hub.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - the hub of `cli` is a finding: the page moved under it, and the hub is not in the change;
/// - the hub of `formats` is one finding for its two pages, which names the move and counts the removal;
/// - the file under `tests` gives none.
#[test]
fn guide_011_a_change_that_removes_and_moves_files_brings_the_hubs_above_them() {
    let (run, printed) = replayed(include_str!("../cases/guides/moved.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-011] crates/faces/cli/AGENTS.md:1",
            "[GUIDE-011] crates/formats/AGENTS.md:1",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-011] crates/faces/cli/AGENTS.md:1"),
        "The change moves `crates/formats/schemas.md` to `crates/faces/cli/schemas.md`, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold."
    );
    assert_eq!(
        said(&run.out, "[GUIDE-011] crates/formats/AGENTS.md:1"),
        "The change moves `crates/formats/schemas.md` to `crates/faces/cli/schemas.md`, and removes or moves 1 more file(s) under this hub, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold."
    );
}

/// A hub in the change, and a `Guides-Ack` trailer with its reason, each answer for the files under their hub.
///
/// Scenario: the same repository and the same change, on a branch whose one commit also brings the hub of `formats` and carries `Guides-Ack` for the hub of `cli`, with a reason.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding.
#[test]
fn a_hub_in_the_change_and_a_trailer_with_its_reason_answer_for_their_hubs() {
    let (run, printed) = replayed(include_str!("../cases/guides/moved-control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), Vec::<String>::new());
}

/// On the fake tree, a deleted file that is held is a finding at the hub above it, and under `--all` too.
///
/// Scenario: the fake tree in git, where the one changed path is a script of `tools` that the change deletes, and git pairs nothing and prints no trailer. `verify --fast` runs, then `verify --fast --all`.
///
/// Expected behavior:
/// - each run prints the one finding, at the hub of `tools`, whole, with the trailer that would answer;
/// - each exits with findings.
#[test]
fn a_deleted_file_is_a_finding_at_the_hub_above_it_and_under_all_too() {
    let fake = || Fake::clean().in_git("D\0tools/run.sh\0", "");
    let wanted = format!(
        "[GUIDE-011] tools/AGENTS.md:1: The change removes `tools/run.sh`, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold. — fix: {FIX} `Guides-Ack: tools/AGENTS.md, <reason>` to a commit of the branch."
    );

    let fast = run("verify --fast", &fake());
    let all = run("verify --fast --all", &fake());

    assert_eq!(fast.out, [wanted.as_str()]);
    assert_eq!(all.out, [wanted.as_str()]);
    assert_eq!(fast.exit, Exit::Findings);
    assert_eq!(all.exit, Exit::Findings);
}

/// The trailer is asked of git for the commits of the branch, by its key alone, and answers when it names the hub.
///
/// Scenario: the same deletion on the fake tree, where git prints a `Guides-Ack` trailer for the hub of `tools`, with a reason.
///
/// Expected behavior:
/// - nothing is printed, and the exit is clean;
/// - git was asked for the trailers of key `Guides-Ack` alone, from the commit that the change is measured from to `HEAD`;
/// - git was asked which files moved, with its own pairing, from that commit.
#[test]
fn the_trailer_is_asked_of_git_by_its_key_for_the_commits_of_the_branch() {
    let fake = Fake::clean().in_git("D\0tools/run.sh\0", "").answering(
        "git log --format=%(trailers:key=Guides-Ack",
        Answer::Exits(
            0,
            "Guides-Ack: tools/AGENTS.md, the script was named by no rule\n".to_owned(),
            String::new(),
        ),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("trailers:key=Guides-Ack"),
        ["git log --format=%(trailers:key=Guides-Ack,unfold) 0123456789ab..HEAD"]
    );
    assert_eq!(
        fake.lines("git diff --name-status -z -M"),
        ["git diff --name-status -z -M --relative 0123456789ab"]
    );
}

/// A git that fails while the trailers are read is a failed tool, and the run exits 2.
///
/// Scenario: the same deletion on the fake tree, where `git log` exits 128 with a fatal line.
///
/// Expected behavior:
/// - no finding is printed;
/// - standard error holds git's failure, which says that the branch was being read and gives git's own line;
/// - the exit says that a tool failed.
#[test]
fn a_git_that_fails_while_the_trailers_are_read_is_a_failed_tool() {
    let fake = Fake::clean().in_git("D\0tools/run.sh\0", "").answering(
        "git log --format=%(trailers:key=Guides-Ack",
        Answer::Exits(128, String::new(), "fatal: bad revision\n".to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(heads(&run.out), Vec::<String>::new());
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `git` failed: `git log` failed while the branch was read. It printed: fatal: bad revision. — fix: Run `git log` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`."
        ]
    );
    assert_eq!(run.exit, Exit::ToolFailed);
}
