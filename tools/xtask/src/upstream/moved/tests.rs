// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Leave, held, leave};
use crate::upstream::pin::{Lines, Omitted, Pin};

/// Two commits and two SHA-256 that read.
const FIRST: &str = "0123456789abcdef0123456789abcdef01234567";
const SECOND: &str = "89abcdef0123456789abcdef0123456789abcdef";
const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OTHER_SHA: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

/// Where the pin under test lies.
const PATH: &str = "upstream/grimp/PIN.toml";

/// One file that a pin leaves out, of 7 bytes, with its entry at `line`.
fn omitted(path: &str, line: u32) -> Omitted {
    Omitted {
        path: path.to_owned(),
        bytes: 7,
        sha256: SHA.to_owned(),
        line,
    }
}

/// A pin of `https://example.org/grimp` at `tag` and `commit`, its three
/// values at lines 3, 4 and 5, which leaves out `omitted`.
fn pin(tag: &str, commit: &str, omitted: Vec<Omitted>) -> Pin {
    Pin {
        repository: "https://example.org/grimp".to_owned(),
        tag: tag.to_owned(),
        commit: commit.to_owned(),
        omitted,
        lines: Lines {
            repository: 3,
            tag: 4,
            commit: 5,
        },
    }
}

fn printed(findings: &[crate::finding::Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// A copy moves when its pin's `commit` differs from the base's, or the base
/// holds no pin for it.
///
/// Scenario: a pin at one commit at the base and at another in the change;
/// then a pin in the change and none at the base.
///
/// Expected behavior:
/// - each copy moved.
#[test]
fn a_copy_moves_when_its_commit_differs_or_the_base_holds_no_pin() {
    let was = pin("v1.0", FIRST, Vec::new());
    let now = pin("v1.1", SECOND, Vec::new());

    assert_eq!(leave(Some(&was), Some(&now)), Leave::Moved);
    assert_eq!(leave(None, Some(&now)), Leave::Moved);
}

/// A pin that a change touches and whose `commit` stands moves nothing.
///
/// Scenario: the pin at the base and the pin of the change state one commit,
/// and the same file left out; the change's pin differs in its `tag`, its
/// `repository` and the lines of its values, as a pin that was edited does.
///
/// Expected behavior:
/// - the copy did not move, and no file of it may leave or come.
#[test]
fn a_pin_that_is_touched_and_whose_commit_stands_moves_nothing() {
    let was = pin("v1.0", FIRST, vec![omitted("tests/large.json", 7)]);
    let mut now = pin("v1.1", FIRST, vec![omitted("tests/large.json", 9)]);
    now.repository = "https://example.org/elsewhere".to_owned();
    now.lines = Lines {
        repository: 1,
        tag: 2,
        commit: 3,
    };

    assert_eq!(leave(Some(&was), Some(&now)), Leave::none());
}

/// A copy with no pin that reads may not change, whatever the base holds.
///
/// Scenario: the change holds no pin that reads for a copy, and the base
/// holds one; then neither holds one.
///
/// Expected behavior:
/// - in both, the copy did not move, and no file of it may leave or come.
#[test]
fn a_copy_with_no_pin_that_reads_may_not_change() {
    let was = pin("v1.0", FIRST, Vec::new());

    assert_eq!(leave(Some(&was), None), Leave::none());
    assert_eq!(leave(None, None), Leave::none());
}

/// While the `commit` stands, an entry that `omitted` gains lets its file
/// leave, and an entry that it loses lets its file come.
///
/// Scenario: at the base the pin leaves out `a.json` and `b.json`; in the
/// change, at the same commit, it leaves out `b.json` and `c.json`, the
/// entry of `b.json` with another size.
///
/// Expected behavior:
/// - `c.json`, which `omitted` gained, may leave, and nothing else may;
/// - `a.json`, which `omitted` lost, may come, and nothing else may;
/// - `b.json`, which both name, may neither leave nor come.
#[test]
fn an_entry_gained_lets_its_file_leave_and_an_entry_lost_lets_it_come() {
    let was = pin(
        "v1.0",
        FIRST,
        vec![omitted("a.json", 7), omitted("b.json", 12)],
    );
    let mut resized = omitted("b.json", 7);
    resized.bytes = 8;
    let now = pin("v1.0", FIRST, vec![resized, omitted("c.json", 12)]);

    let stands = leave(Some(&was), Some(&now));

    assert_eq!(
        stands,
        Leave::Stands {
            may_leave: vec!["c.json".to_owned()],
            may_come: vec!["a.json".to_owned()],
        }
    );
    assert!(stands.lets_leave("c.json") && stands.lets_come("a.json"));
    for (file, may) in [
        ("a.json", stands.lets_leave("a.json")),
        ("b.json", stands.lets_leave("b.json")),
        ("b.json", stands.lets_come("b.json")),
        ("c.json", stands.lets_come("c.json")),
        ("d.json", stands.lets_leave("d.json")),
        ("d.json", stands.lets_come("d.json")),
    ] {
        assert!(!may, "{file}");
    }
}

/// A copy that moved may lose and gain any file.
///
/// Scenario: a copy that moved, and a file that no entry names.
///
/// Expected behavior:
/// - the file may leave, and it may come.
#[test]
fn a_copy_that_moved_may_lose_and_gain_any_file() {
    assert!(Leave::Moved.lets_leave("tests/test_graph.py"));
    assert!(Leave::Moved.lets_come("tests/test_graph.py"));
}

/// A pin that moves from one release to another, and a pin that only its
/// comments change, are no finding.
///
/// Scenario: a pin whose `tag` and `commit` both differ from the base's,
/// and which also names another repository and leaves another file out;
/// then a pin that states what the base's states, at other lines.
///
/// Expected behavior:
/// - neither gives a finding.
#[test]
fn a_pin_that_moves_to_another_release_and_a_pin_that_states_the_same_are_no_finding() {
    let was = pin("v1.0", FIRST, vec![omitted("a.json", 7)]);
    let mut released = pin("v1.1", SECOND, vec![omitted("b.json", 7)]);
    released.repository = "https://example.org/elsewhere".to_owned();
    let mut commented = was.clone();
    commented.lines = Lines {
        repository: 8,
        tag: 9,
        commit: 10,
    };

    assert_eq!(held("main", PATH, &was, &released), Vec::new());
    assert_eq!(held("main", PATH, &was, &commented), Vec::new());
}

/// A `commit` that moves under a `tag` that stands is a finding at the
/// commit's line.
///
/// Scenario: the change's pin states another commit than the base's, under
/// the same tag `v1.0`; it also names another repository.
///
/// Expected behavior:
/// - one finding, at line 5, which names the tag that stands;
/// - nothing is said of the repository, since the commit moved.
#[test]
fn a_commit_that_moves_under_a_tag_that_stands_is_a_finding_at_its_line() {
    let was = pin("v1.0", FIRST, Vec::new());
    let mut now = pin("v1.0", SECOND, Vec::new());
    now.repository = "https://example.org/elsewhere".to_owned();

    assert_eq!(
        printed(&held("main", PATH, &was, &now)),
        [
            "[UPSTREAM-001] upstream/grimp/PIN.toml:5: The change against `main` moves the pin's `commit` and leaves its `tag` at `v1.0`. — fix: Move `tag` to the release that the commit is, or restore `commit`; a copy moves from one release to another, and a release's tag names one commit."
        ]
    );
}

/// Under a `commit` that stands, a `repository` or a `tag` that changes is a
/// finding at its line, which says the key.
///
/// Scenario: the change's pin states the base's commit; in turn it names
/// another repository, another tag, and both.
///
/// Expected behavior:
/// - the repository alone is one finding at line 3, which names
///   `repository`, what it was and what it is;
/// - the tag alone is one finding at line 4, which names `tag`;
/// - both are two findings, the repository's first.
#[test]
fn under_a_commit_that_stands_a_repository_or_a_tag_that_changes_is_a_finding() {
    let was = pin("v1.0", FIRST, Vec::new());
    let mut elsewhere = was.clone();
    elsewhere.repository = "https://example.org/elsewhere".to_owned();
    let tagged = pin("v1.1", FIRST, Vec::new());
    let mut both = tagged.clone();
    both.repository = "https://example.org/elsewhere".to_owned();
    let repository = "[UPSTREAM-001] upstream/grimp/PIN.toml:3: The change against `main` changes the pin's `repository` from `https://example.org/grimp` to `https://example.org/elsewhere`, and its `commit` is as it was. — fix: Restore `repository`; while its `commit` is as it was, a pin changes only in the entries of `omitted`.";
    let tag = "[UPSTREAM-001] upstream/grimp/PIN.toml:4: The change against `main` changes the pin's `tag` from `v1.0` to `v1.1`, and its `commit` is as it was. — fix: Restore `tag`; while its `commit` is as it was, a pin changes only in the entries of `omitted`.";

    assert_eq!(printed(&held("main", PATH, &was, &elsewhere)), [repository]);
    assert_eq!(printed(&held("main", PATH, &was, &tagged)), [tag]);
    assert_eq!(printed(&held("main", PATH, &was, &both)), [repository, tag]);
}

/// Under a `commit` that stands, the size and the SHA-256 of a file that the
/// pin leaves out stand too, and an entry gained or lost is no finding.
///
/// Scenario: at the base the pin leaves out `a.json`, `b.json`, `c.json`
/// and `d.json`. In the change, at the same commit: `a.json` has another
/// size, `b.json` another SHA-256, `c.json` both, `d.json` is gone and
/// `e.json` is gained; the entries stand at lines 7, 12, 17 and 22.
///
/// Expected behavior:
/// - one finding at line 7, which names the `bytes` of `a.json`;
/// - one at line 12, which names the `sha256` of `b.json`;
/// - one at line 17, which names both of `c.json`;
/// - none for the entry lost, and none for the entry gained.
#[test]
fn under_a_commit_that_stands_the_size_and_the_sha_of_a_file_left_out_stand_too() {
    let names = ["a.json", "b.json", "c.json", "d.json"];
    let was = pin(
        "v1.0",
        FIRST,
        names.iter().map(|name| omitted(name, 1)).collect(),
    );
    let (mut a, mut b, mut c) = (
        omitted("a.json", 7),
        omitted("b.json", 12),
        omitted("c.json", 17),
    );
    a.bytes = 8;
    b.sha256 = OTHER_SHA.to_owned();
    (c.bytes, c.sha256) = (8, OTHER_SHA.to_owned());
    let now = pin("v1.0", FIRST, vec![a, b, c, omitted("e.json", 22)]);
    let said = |line: u32, what: &str, file: &str| {
        format!(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:{line}: The change against `main` changes the {what} of `{file}`, a file that the pin leaves out, and the pin's `commit` is as it was. — fix: Restore the entry; a file of one commit has one size and one SHA-256."
        )
    };

    assert_eq!(
        printed(&held("main", PATH, &was, &now)),
        [
            said(7, "`bytes`", "a.json"),
            said(12, "`sha256`", "b.json"),
            said(17, "`bytes` and the `sha256`", "c.json"),
        ]
    );
}
