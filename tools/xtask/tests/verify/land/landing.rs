// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `land` prints and asks of GitHub once it has judged: the message,
//! the one merge, and nothing merged by `--check`; and what it does when a
//! program fails.

use xtask::finding::Exit;

use super::{HEAD, MERGED, MESSAGE, answering, assert_may_land};
use crate::fake::{Answer, exits, run, tool_lines};

/// The command line of the merge of pull request 83, up to its message.
const MERGE: &str = "gh api --method PUT repos/{owner}/{repo}/pulls/83/merge";

/// What GitHub answers for a merge that it made, as its API documents it.
const MERGED_ANSWER: &str = "{\"sha\":\"0123456789abcdef0123456789abcdef01234567\",\"merged\":true,\"message\":\"Pull Request successfully merged\"}";

/// `--check` prints the message that the pull request would land with, and
/// merges nothing.
///
/// Scenario: `land --check 83` runs over the pull request that may land.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits clean;
/// - standard output is exactly the message: the title and ` (#83)`, a
///   blank line, the text of `## Task`, a blank line, the one `Test-Change`
///   and the one co-author;
/// - standard error is the one note that it may land at its head, which
///   names the command that lands it;
/// - no merge is asked of GitHub.
#[test]
fn check_prints_the_message_it_would_land_with_and_merges_nothing() {
    let fake = answering(&assert_may_land());

    let run = run("land --check 83", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, MESSAGE);
    assert_eq!(
        run.err,
        [
            "note: pull request 83 may land at its head `afe4349ab4`: `cargo xtask land 83` squashes it onto `main` with the message on standard output."
        ]
    );
    assert_eq!(fake.lines("/merge"), Vec::<String>::new());
}

/// A branch whose every commit is a merge gives git's parser nothing, and
/// its message no trailer.
///
/// Scenario: `land --check 83` runs over the pull request that may land,
/// with each of its 28 commits that are no merge said to have two parents,
/// as its six merges have.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - the answers held 28 commits of one parent before the change;
/// - it exits clean;
/// - git's trailer parser runs once, on the composed message alone, and
///   the head's message is written to no file;
/// - standard output is the title and ` (#83)`, a blank line, and the text
///   of `## Task` alone.
#[test]
fn a_branch_whose_every_commit_is_a_merge_gives_git_nothing_and_its_message_no_trailer() {
    let case = assert_may_land();
    assert_eq!(case.matches("\"parents\":1,").count(), 28);
    let fake = answering(&case.replace("\"parents\":1,", "\"parents\":2,"))
        .answering("land/83/message.txt", exits(0, ""));

    let run = run("land --check 83", &fake);

    let parsed = fake.lines("git interpret-trailers");
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(parsed.len(), 1);
    assert!(parsed[0].ends_with("-- /r/target/xtask/land/83/message.txt"));
    assert_eq!(
        fake.written(&format!("/r/target/xtask/land/83/{HEAD}.txt")),
        None
    );
    assert_eq!(run.out, MESSAGE[..3]);
}

/// `land` squashes what nothing holds, naming the head and the message.
///
/// Scenario: `land 83` runs over the pull request that may land, and GitHub
/// answers the merge with the commit it made.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits clean;
/// - one merge is asked, exactly the command line below: a squash that
///   names the head as `sha`, the title and ` (#83)` as its subject, and
///   the message's body;
/// - standard output is the message;
/// - standard error is the one note that it landed, at its head, as the
///   commit `0123456789` on `main`.
#[test]
fn land_squashes_what_nothing_holds_naming_the_head_and_the_message() {
    let fake = answering(&assert_may_land()).answering(MERGE, exits(0, MERGED_ANSWER));

    let run = run("land 83", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("/merge"),
        [format!(
            "{MERGE} -f merge_method=squash -f sha={HEAD} -f commit_title={} -f commit_message={}",
            MESSAGE[0],
            MESSAGE[2..].join("\n")
        )]
    );
    assert_eq!(run.out, MESSAGE);
    assert_eq!(
        run.err,
        [
            "note: pull request 83 landed at its head `afe4349ab4`, as the commit `0123456789` on `main`."
        ]
    );
}

/// A merge that GitHub refuses is a failure of `gh`, and says how to see
/// why.
///
/// Scenario: `land 83` runs over the pull request that may land, and `gh`
/// exits 1 at the merge, saying that the head branch was modified.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with a failed tool, and prints nothing on standard output;
/// - standard error holds exactly one line of a failed tool, which quotes
///   what `gh` said and names `land --check 83`.
#[test]
fn a_merge_that_github_refuses_is_a_failure_of_gh() {
    let fake = answering(&assert_may_land()).answering(
        MERGE,
        Answer::Exits(
            1,
            "{\"message\":\"Head branch was modified. Review and try the merge again.\",\"status\":\"409\"}".to_owned(),
            "gh: Head branch was modified. Review and try the merge again. (HTTP 409)\n".to_owned(),
        ),
    );

    let run = run("land 83", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `gh` failed: GitHub did not answer for the merge: `gh api` exited 1, and said: gh: Head branch was modified. Review and try the merge again. (HTTP 409). — fix: Run `cargo xtask land --check 83`: it says whether the head moved or another reason holds the pull request. `land` merges nothing that it has not judged."
        ]
    );
}

/// A merge whose answer does not say it merged is a failure of `gh`.
///
/// Scenario: `land 83` runs over the pull request that may land, and GitHub
/// answers the merge with `merged` false.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with a failed tool;
/// - standard error holds exactly one line of a failed tool, which says
///   that the answer for the merge does not say that it merged.
#[test]
fn a_merge_whose_answer_does_not_say_it_merged_is_a_failure_of_gh() {
    let fake = answering(&assert_may_land()).answering(
        MERGE,
        exits(
            0,
            "{\"sha\":null,\"merged\":false,\"message\":\"Pull Request is not mergeable\"}",
        ),
    );

    let run = run("land 83", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `gh` failed: GitHub's answer for the merge is not what `land` reads. It does not say that the pull request was merged. — fix: Run `gh --version`, and use a `gh` that answers in GitHub's own JSON; then run `cargo xtask land --check` again."
        ]
    );
}

/// A merge whose answer is not JSON is a failure of `gh`, which says so in a sentence.
///
/// Scenario: `land 83` runs over the pull request that may land, and GitHub
/// answers the merge with the text `merged`.
///
/// Expected behavior:
/// - it exits with a failed tool;
/// - standard error holds exactly the one line of a failed tool below,
///   which says that the answer for the merge is not JSON.
#[test]
fn a_merge_whose_answer_is_not_json_is_a_failure_of_gh() {
    let fake = answering(&assert_may_land()).answering(MERGE, exits(0, "merged"));

    let run = run("land 83", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `gh` failed: GitHub's answer for the merge is not what `land` reads. It is not JSON (expected value at line 1 column 1). — fix: Run `gh --version`, and use a `gh` that answers in GitHub's own JSON; then run `cargo xtask land --check` again."
        ]
    );
}

/// `land` merges nothing that a reason holds.
///
/// Scenario: `land 91` runs over the recorded answers of the merged pull
/// request 91, and `land 83` over pull request 83 as recorded, behind
/// `main`; each would be answered at the merge.
///
/// Expected behavior:
/// - each exits with findings;
/// - no merge is asked of GitHub in either.
#[test]
fn land_merges_nothing_that_a_reason_holds() {
    let merged = answering(MERGED).answering("/merge", exits(0, MERGED_ANSWER));
    let behind = answering(super::OPEN_BEHIND).answering("/merge", exits(0, MERGED_ANSWER));

    let first = run("land 91", &merged);
    let second = run("land 83", &behind);

    assert_eq!(first.exit, Exit::Findings);
    assert_eq!(second.exit, Exit::Findings);
    assert_eq!(merged.lines("/merge"), Vec::<String>::new());
    assert_eq!(behind.lines("/merge"), Vec::<String>::new());
}

/// A `gh` that is not on `PATH`, or that GitHub does not answer, is a
/// failure of `gh`, and nothing is judged.
///
/// Scenario: `land --check 83` runs on a machine whose `gh` is not found;
/// then on one whose `gh` exits 1 for the pull request, saying `Not Found`.
///
/// Expected behavior:
/// - each exits with a failed tool, and prints no finding;
/// - the first's one line names `gh` as not found on `PATH`, and how to
///   install it and sign it in;
/// - the second's one line quotes what `gh` said, and says to mend it.
#[test]
fn a_gh_that_is_missing_or_unanswered_is_a_failure_of_gh_and_nothing_is_judged() {
    let rules = super::answering("");
    let missing = rules.answering("gh api", Answer::Missing);
    let unanswered = super::answering("").answering(
        "gh api repos/{owner}/{repo}/pulls/83 --jq",
        Answer::Exits(1, String::new(), "gh: Not Found (HTTP 404)\n".to_owned()),
    );

    let first = run("land --check 83", &missing);
    let second = run("land --check 83", &unanswered);

    assert_eq!(first.exit, Exit::ToolFailed);
    assert_eq!(first.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&first.err),
        [
            "tool `gh` failed: The program `gh` was not found on `PATH`. — fix: Install GitHub's command line, `gh`, and sign it in with `gh auth login`, or give it a token in `GH_TOKEN`."
        ]
    );
    assert_eq!(second.exit, Exit::ToolFailed);
    assert_eq!(second.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&second.err),
        [
            "tool `gh` failed: GitHub did not answer for the pull request: `gh api repos/{owner}/{repo}/pulls/83` exited 1, and said: gh: Not Found (HTTP 404). — fix: Mend what `gh` said, such as its sign-in or the pull request's number, and run `cargo xtask land --check` again."
        ]
    );
}

/// An answer that is not JSON is a failure of `gh`.
///
/// Scenario: `land --check 83` runs on a machine whose `gh` prints a page
/// of HTML for the pull request.
///
/// Expected behavior:
/// - it exits with a failed tool;
/// - its one line says that the answer for the pull request is not what
///   `land` reads, since it is not JSON.
#[test]
fn an_answer_that_is_not_json_is_a_failure_of_gh() {
    let fake = super::answering("").answering(
        "gh api repos/{owner}/{repo}/pulls/83 --jq",
        exits(0, "<html>sign in</html>\n"),
    );

    let run = run("land --check 83", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    let lines = tool_lines(&run.err);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with(
        "tool `gh` failed: GitHub's answer for the pull request is not what `land` reads. It is not JSON ("
    ));
}
