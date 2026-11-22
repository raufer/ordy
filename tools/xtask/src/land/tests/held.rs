// SPDX-License-Identifier: MIT OR Apache-2.0
//! The held paths, the file of code owners, the code owner and the owner's
//! approvals.

use crate::land::answers::Review;
use crate::land::held::{approved, holds, owner, paths, unheaded};

/// The file that names the files that judge a change.
const GOVERNANCE: &str = include_str!("../../../../../GOVERNANCE.md");

/// The file of code owners, in the first of the places that GitHub reads
/// one.
const CODEOWNERS: &str = include_str!("../../../../../.github/CODEOWNERS");

/// The head that the reviews of these tests are about.
const HEAD: &str = "afe4349ab471263e3917b4183d11c3318c4db201";

/// The held paths are what `GOVERNANCE.md` names as the files that judge a
/// change, less what that page lets merge as any other change.
///
/// Scenario: the line of `GOVERNANCE.md` that opens "Every change to the
/// files that judge a change" is read from the file itself. Its first
/// sentence and each that opens "So are" list the files; their code spans
/// are the members, less one that opens with `[`, a table of the root
/// `Cargo.toml` that the first names beside it. The exception is read from
/// the page too: the code spans of the line's sentence that says a change
/// "merges as any other does".
///
/// Expected behavior:
/// - two sentences list the files;
/// - the sentence of the exception names `tools/xtask/` alone;
/// - the two name 40 paths and patterns;
/// - the held paths are exactly those 40 less the exception, as a set.
#[test]
fn the_held_paths_are_what_governance_md_names_as_the_files_that_judge_a_change() {
    let line = GOVERNANCE
        .lines()
        .find(|line| line.contains("**Every change to the files that judge a change:**"))
        .expect("the line is there");
    let spans =
        |text: &'static str| -> Vec<&'static str> { text.split('`').skip(1).step_by(2).collect() };
    let sentences: Vec<&'static str> = line.split(". ").collect();
    let listing: Vec<&'static str> = sentences
        .iter()
        .enumerate()
        .filter(|(at, sentence)| *at == 0 || sentence.starts_with("So are"))
        .map(|(_, sentence)| *sentence)
        .collect();
    let exception = sentences
        .iter()
        .find(|sentence| sentence.contains("merges as any other does"))
        .expect("the page states its exception");
    let excepted = spans(exception);
    let mut named: Vec<&str> = listing
        .iter()
        .flat_map(|sentence| spans(sentence))
        .filter(|span| !span.starts_with('['))
        .collect();
    named.sort_unstable();
    named.dedup();
    let count = named.len();
    named.retain(|span| !excepted.contains(span));
    let mut held = paths().to_vec();
    held.sort_unstable();

    assert_eq!(listing.len(), 2);
    assert_eq!(excepted, ["tools/xtask/"]);
    assert_eq!(count, 40);
    assert_eq!(held, named);
}

/// The file of code owners has a line for each held path and no other, and
/// every line names the same one user.
///
/// Scenario: `.github/CODEOWNERS` is read from the file itself, each line
/// that holds more than a comment as its pattern, its first word, as the
/// reader of the code owner splits a line. Each held path is spelt as
/// GitHub reads a pattern: one that opens with `**/` as it is, any other
/// behind a `/`, which anchors it at the top of the tree.
///
/// Expected behavior:
/// - the reader of the code owner reads the file: every line names the
///   same one user, and no team or address;
/// - no held path, so spelt, lacks its line;
/// - no line's pattern is other than a held path so spelt;
/// - the patterns are the held paths so spelt, one line for each, in the
///   order of `held::paths`.
#[test]
fn the_file_of_code_owners_has_a_line_for_each_held_path_and_no_other() {
    let patterns: Vec<&str> = CODEOWNERS
        .lines()
        .filter_map(|line| {
            line.split_whitespace()
                .take_while(|word| !word.starts_with('#'))
                .next()
        })
        .collect();
    let spelt: Vec<String> = paths()
        .iter()
        .map(|path| {
            if path.starts_with("**/") {
                (*path).to_owned()
            } else {
                format!("/{path}")
            }
        })
        .collect();
    let lacking: Vec<&str> = spelt
        .iter()
        .map(String::as_str)
        .filter(|path| !patterns.contains(path))
        .collect();
    let other: Vec<&str> = patterns
        .iter()
        .copied()
        .filter(|pattern| !spelt.iter().any(|path| path == pattern))
        .collect();

    let read = owner(CODEOWNERS);

    assert!(read.is_ok(), "{read:?}");
    assert_eq!(lacking, Vec::<&str>::new());
    assert_eq!(other, Vec::<&str>::new());
    assert_eq!(patterns, spelt);
}

/// A path is held when it is a held file, lies in a held folder, or bears a
/// held name in any folder.
///
/// Scenario: each held path that is no pattern is asked of itself; then
/// paths beside them: files in held folders, a settings file of each
/// program at the top and deeper, each place of a file of code owners, one
/// deeper, and the page itself; and paths that a held one only begins or
/// resembles.
///
/// Expected behavior:
/// - each held path that opens with no `**/` holds itself;
/// - each of the thirty-five paths of the first list is held;
/// - none of the ten paths of the second list is held, a `conftest.py`
///   among them.
#[test]
fn a_path_is_held_when_it_is_a_held_file_lies_in_a_held_folder_or_bears_a_held_name() {
    for path in paths().iter().filter(|path| !path.starts_with("**/")) {
        assert!(holds(path), "{path}");
    }
    for path in [
        "deny.toml",
        "Cargo.toml",
        ".github/workflows/ci.yml",
        ".perch/rules/a/b.yaml",
        ".claude/hooks/hook.sh",
        ".claude/settings.local.json",
        "clippy.toml",
        "crates/formats/clippy.toml",
        "crates/formats/.clippy.toml",
        "rustfmt.toml",
        "tools/xtask/.rustfmt.toml",
        "rust-toolchain",
        "crates/hosts/importa/rust-toolchain.toml",
        ".cargo/config",
        "crates/formats/.cargo/config.toml",
        ".github/rules.toml",
        ".github/CODEOWNERS",
        "CODEOWNERS",
        "docs/CODEOWNERS",
        "crates/CODEOWNERS",
        "GOVERNANCE.md",
        "python/pyproject.toml",
        "pyproject.toml",
        "python/ruff.toml",
        "python/src/.ruff.toml",
        "python/pyrightconfig.json",
        "python/pytest.ini",
        "python/pytest.toml",
        ".pytest.toml",
        "setup.cfg",
        "python/.importlinter",
        ".config/nextest.toml",
        "tools/xtask/nextest.toml",
        "crates/formats/.claude/settings.json",
        ".mcp.json",
    ] {
        assert!(holds(path), "{path}");
    }
    for path in [
        "crates/formats/Cargo.toml",
        "deny.toml.orig",
        ".github/workflowsx/a.yml",
        "tools/xtask/src/lib.rs",
        "perch.yml",
        "crates/formats/myclippy.toml",
        ".cargo/config.toml.bak",
        "docs/governance.md",
        "python/tests/conftest.py",
        ".config/other.toml",
    ] {
        assert!(!holds(path), "{path}");
    }
}

/// The code owner is the one user that every line of the file names, as
/// its first line spells it.
///
/// Scenario: a file of a comment, a line that names `@maintainer` with a
/// comment of its own after it, a blank line and a line that names
/// `@Maintainer`; then six files that each break the form in one place, and
/// three that name no owner.
///
/// Expected behavior:
/// - the first file's owner is `maintainer`, as its first line spells it;
/// - a line of two users, of a team, of an address, of no owner, of an
///   owner with no name, and a later line of another user are each the
///   line that is out of form, by its number and its text;
/// - a file of comments alone, an empty one, and one of blank lines alone
///   name no owner: line 1 with no text.
#[test]
fn the_code_owner_is_the_one_user_that_every_line_names() {
    let text = "# Who approves.\n* @maintainer # every path\n\n/docs/ @Maintainer\n";

    assert_eq!(owner(text), Ok("maintainer".to_owned()));
    for (text, line, written) in [
        ("* @maintainer @other\n", 1, "* @maintainer @other"),
        ("* @an-org/a-team\n", 1, "* @an-org/a-team"),
        ("* writer@example.org\n", 1, "* writer@example.org"),
        ("# owners\n*\n", 2, "*"),
        ("* @\n", 1, "* @"),
        (
            "* @maintainer\n/docs/ @other # not the same\n",
            2,
            "/docs/ @other # not the same",
        ),
    ] {
        assert_eq!(owner(text), Err((line, written.to_owned())), "{text}");
    }
    for text in ["# owners alone\n", "", "\n\n"] {
        assert_eq!(owner(text), Err((1, String::new())), "{text:?}");
    }
}

/// A user approved a head when their latest review that decides approves
/// that head, and a review that names no commit approves none.
///
/// Scenario: the reviews of `maintainer` are asked about the head in eleven
/// sequences, each given as GitHub lists them, the oldest first; and the
/// notes of reviews that name no commit are asked.
///
/// Expected behavior:
/// - no review, an approval of another commit, an approval then a request
///   for changes, a dismissed review, another user's approval, and an
///   approval that names no commit each approve nothing;
/// - an approval of the head, an approval then a comment, a request for
///   changes then an approval, an approval then a pending review, and an
///   approval by `Maintainer` each approve the head;
/// - of an approval of the head and two reviews that name no commit, one of
///   an account that is gone, the notes are exactly the two, in order.
#[test]
fn a_user_approved_a_head_when_their_latest_review_that_decides_approves_it() {
    let review = |login: &str, state: &str, commit: Option<&str>| Review {
        login: login.to_owned(),
        state: state.to_owned(),
        commit: commit.map(str::to_owned),
    };
    let head = Some(HEAD);
    let other = Some("0123456789abcdef0123456789abcdef01234567");
    let refused = [
        vec![],
        vec![review("maintainer", "APPROVED", other)],
        vec![
            review("maintainer", "APPROVED", head),
            review("maintainer", "CHANGES_REQUESTED", head),
        ],
        vec![review("maintainer", "DISMISSED", head)],
        vec![review("someone", "APPROVED", head)],
        vec![review("maintainer", "APPROVED", None)],
    ];
    let accepted = [
        vec![review("maintainer", "APPROVED", head)],
        vec![
            review("maintainer", "APPROVED", head),
            review("maintainer", "COMMENTED", head),
        ],
        vec![
            review("maintainer", "CHANGES_REQUESTED", head),
            review("maintainer", "APPROVED", head),
        ],
        vec![
            review("maintainer", "APPROVED", head),
            review("maintainer", "PENDING", head),
        ],
        vec![review("Maintainer", "APPROVED", head)],
    ];
    let noted = [
        review("maintainer", "APPROVED", head),
        review("maintainer", "APPROVED", None),
        review("", "COMMENTED", None),
    ];

    for reviews in &refused {
        assert!(!approved(reviews, "maintainer", HEAD), "{reviews:?}");
    }
    for reviews in &accepted {
        assert!(approved(reviews, "maintainer", HEAD), "{reviews:?}");
    }
    assert_eq!(
        unheaded(&noted),
        [
            "a review `APPROVED` by `maintainer` names no commit, so it approves no head.",
            "a review `COMMENTED` by an account that is gone names no commit, so it approves no head.",
        ]
    );
}
