// SPDX-License-Identifier: MIT OR Apache-2.0
//! The held paths, the code owners and their approvals.

use crate::land::answers::Review;
use crate::land::held::{approved, holds, owners, paths};

/// The file that names the files that judge a change.
const GOVERNANCE: &str = include_str!("../../../../../GOVERNANCE.md");

/// The head that the reviews of these tests are about.
const HEAD: &str = "afe4349ab471263e3917b4183d11c3318c4db201";

/// The held paths are what `GOVERNANCE.md` names as the files that judge a
/// change, less the stated exceptions.
///
/// Scenario: the members are the code spans of the line of `GOVERNANCE.md`
/// that opens "Every change to the files that judge a change", read from
/// the file itself, less the three that the held paths leave out by rule:
/// `[workspace.lints]`, a table of the root `Cargo.toml`, which is held
/// whole; `ci-ok`, a check and no path; and `tools/xtask/`, which the same
/// line lets merge as any other change until the tool is complete.
///
/// Expected behavior:
/// - the line names 15 code spans, `tools/xtask/` twice among them;
/// - the held paths are exactly the 11 others, as a set.
#[test]
fn the_held_paths_are_what_governance_md_names_as_the_files_that_judge_a_change() {
    let line = GOVERNANCE
        .lines()
        .find(|line| line.contains("**Every change to the files that judge a change:**"))
        .expect("the line is there");
    let spans: Vec<&str> = line.split('`').skip(1).step_by(2).collect();
    let mut named: Vec<&str> = spans
        .iter()
        .copied()
        .filter(|span| !["[workspace.lints]", "ci-ok", "tools/xtask/"].contains(span))
        .collect();
    named.sort_unstable();
    let mut held = paths().to_vec();
    held.sort_unstable();

    assert_eq!(spans.len(), 15);
    assert_eq!(
        spans.iter().filter(|span| **span == "tools/xtask/").count(),
        2
    );
    assert_eq!(held, named);
}

/// A path is held when it is a held file or lies in a held folder.
///
/// Scenario: each held path is asked of itself, then twelve paths beside
/// them: files in held folders, a held folder itself, and paths that a
/// held one only begins or resembles.
///
/// Expected behavior:
/// - each held path holds itself;
/// - `deny.toml`, `Cargo.toml`, `.github/workflows/ci.yml`,
///   `.github/workflows/`, `.perch/rules/a/b.yaml` and
///   `.claude/hooks/hook.sh` are held;
/// - `crates/formats/Cargo.toml`, `deny.toml.orig`,
///   `.github/workflowsx/a.yml`, `.github/rules.toml`,
///   `tools/xtask/src/lib.rs` and `perch.yml` are not.
#[test]
fn a_path_is_held_when_it_is_a_held_file_or_lies_in_a_held_folder() {
    for path in paths() {
        assert!(holds(path), "{path}");
    }
    for path in [
        "deny.toml",
        "Cargo.toml",
        ".github/workflows/ci.yml",
        ".github/workflows/",
        ".perch/rules/a/b.yaml",
        ".claude/hooks/hook.sh",
    ] {
        assert!(holds(path), "{path}");
    }
    for path in [
        "crates/formats/Cargo.toml",
        "deny.toml.orig",
        ".github/workflowsx/a.yml",
        ".github/rules.toml",
        "tools/xtask/src/lib.rs",
        "perch.yml",
    ] {
        assert!(!holds(path), "{path}");
    }
}

/// The code owners are each user that a line names after its pattern, once,
/// as the file first spells them.
///
/// Scenario: a file of code owners holds a comment, a line that names
/// `@maintainer`, a team, an address and a comment of its own, a line that
/// names `@Maintainer` and `@second`, a blank line, and a line that is a
/// pattern alone.
///
/// Expected behavior:
/// - the owners are exactly `maintainer` and `second`: no team, no address,
///   no word of a comment, no pattern, and the second spelling of
///   `maintainer` not again.
#[test]
fn the_code_owners_are_each_user_that_a_line_names_after_its_pattern_once() {
    let text = "# Who approves.\n* @maintainer @an-org/a-team writer@example.org # @not-an-owner\n/docs/ @Maintainer @second\n\n@a-pattern\n";

    assert_eq!(owners(text), ["maintainer", "second"]);
}

/// A user approved a head when their latest review that decides approves
/// that head.
///
/// Scenario: the reviews of `maintainer` are asked about the head in ten
/// sequences, each given as GitHub lists them, the oldest first.
///
/// Expected behavior:
/// - no review, an approval of another commit, an approval then a request
///   for changes, a dismissed review, and another user's approval each
///   approve nothing;
/// - an approval of the head, an approval then a comment, a request for
///   changes then an approval, an approval then a pending review, and an
///   approval by `Maintainer` each approve the head.
#[test]
fn a_user_approved_a_head_when_their_latest_review_that_decides_approves_it() {
    let review = |login: &str, state: &str, commit: &str| Review {
        login: login.to_owned(),
        state: state.to_owned(),
        commit: commit.to_owned(),
    };
    let other = "0123456789abcdef0123456789abcdef01234567";
    let refused = [
        vec![],
        vec![review("maintainer", "APPROVED", other)],
        vec![
            review("maintainer", "APPROVED", HEAD),
            review("maintainer", "CHANGES_REQUESTED", HEAD),
        ],
        vec![review("maintainer", "DISMISSED", HEAD)],
        vec![review("someone", "APPROVED", HEAD)],
    ];
    let accepted = [
        vec![review("maintainer", "APPROVED", HEAD)],
        vec![
            review("maintainer", "APPROVED", HEAD),
            review("maintainer", "COMMENTED", HEAD),
        ],
        vec![
            review("maintainer", "CHANGES_REQUESTED", HEAD),
            review("maintainer", "APPROVED", HEAD),
        ],
        vec![
            review("maintainer", "APPROVED", HEAD),
            review("maintainer", "PENDING", HEAD),
        ],
        vec![review("Maintainer", "APPROVED", HEAD)],
    ];

    for reviews in &refused {
        assert!(!approved(reviews, "maintainer", HEAD), "{reviews:?}");
    }
    for reviews in &accepted {
        assert!(approved(reviews, "maintainer", HEAD), "{reviews:?}");
    }
}
