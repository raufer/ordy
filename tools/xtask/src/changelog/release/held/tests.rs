// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGELOG.md` held to the entries: the page that agrees, the page with
//! no entry, the page that is missing, and the page that differs.

use super::held;
use crate::changelog::release::entry::{Change, Entry};
use crate::changelog::release::version::Version;

/// Returns the entry of `0.1.0`, of 21 November 2026, with one change added.
fn entry() -> Entry {
    Entry {
        version: Version {
            major: 0,
            minor: 1,
            patch: 0,
        },
        day: "2026-11-21".to_owned(),
        changes: vec![Change {
            name: "first".to_owned(),
            kind: "added".to_owned(),
            breaks: false,
            surfaces: vec!["output.v1".to_owned()],
            text: "The line is printed.".to_owned(),
        }],
    }
}

/// The page that the entry of [`entry`] gives.
const PAGE: &str = "# Changelog\n\nEach release of importa and what it changed on a surface, newest first. `cargo xtask release` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n\n## 0.1.0 - 2026-11-21\n\n### Added\n\n- The line is printed. [`output.v1`]\n";

/// Returns each finding as its line.
fn printed(entries: &[Entry], committed: Option<&str>) -> Vec<String> {
    held(entries, committed)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A page that is what the entries give is no finding, and neither is no page with no entry.
///
/// Scenario: the page that the entry of `0.1.0` gives is held to that entry; then no page is held to no entry.
///
/// Expected behavior:
/// - neither gives a finding.
#[test]
fn a_page_that_is_what_the_entries_give_is_no_finding() {
    assert_eq!(printed(&[entry()], Some(PAGE)), Vec::<String>::new());
    assert_eq!(printed(&[], None), Vec::<String>::new());
}

/// A page with no entry under it is a finding at the page.
///
/// Scenario: the tree holds a page, and no entry.
///
/// Expected behavior:
/// - one `CHANGE-003` finding at line 1 of `CHANGELOG.md`, which says that no entry is under `releases/`, and whose fix is to remove the page.
#[test]
fn a_page_with_no_entry_is_a_finding_at_the_page() {
    assert_eq!(
        printed(&[], Some(PAGE)),
        [
            "[CHANGE-003] CHANGELOG.md:1: `CHANGELOG.md` exists, and no release's entry is under `releases/`. — fix: Remove `CHANGELOG.md`: `cargo xtask release` writes it at the first release, from that release's entry."
        ]
    );
}

/// An entry with no page is a finding at the page.
///
/// Scenario: the tree holds the entry of `0.1.0`, and no page that reads.
///
/// Expected behavior:
/// - one `CHANGE-003` finding at line 1 of `CHANGELOG.md`, which says that the page is missing and that the entries give one, and whose fix is to restore what the command wrote.
#[test]
fn an_entry_with_no_page_is_a_finding_at_the_page() {
    assert_eq!(
        printed(&[entry()], None),
        [
            "[CHANGE-003] CHANGELOG.md:1: `CHANGELOG.md` is missing, or is not UTF-8 text, and the entries under `releases/` give one. — fix: Restore `CHANGELOG.md` and the entries under `releases/` as `cargo xtask release` wrote them: the command alone writes them, and nobody edits either."
        ]
    );
}

/// A page that differs from what the entries give is a finding at the first line that differs.
///
/// Scenario: the page of the entry of `0.1.0` is held to that entry with one word of its change's line altered, at line 9; then cut short after its heading, so that it ends at line 6; then with a line added after its last.
///
/// Expected behavior:
/// - the first is one `CHANGE-003` finding at line 9 of `CHANGELOG.md`, which says that the page is not what the entries give, and whose fix is to restore what the command wrote;
/// - the second is one at line 7, the first line that the page lacks;
/// - the third is one at line 10, the line that the entries do not give.
#[test]
fn a_page_that_differs_is_a_finding_at_the_first_line_that_differs() {
    let altered = PAGE.replace("is printed", "was printed");
    let cut = PAGE.replace("### Added\n\n- The line is printed. [`output.v1`]\n", "");
    let longer = format!("{PAGE}- One more line.\n");
    let at = |line: u32| {
        vec![format!(
            "[CHANGE-003] CHANGELOG.md:{line}: `CHANGELOG.md` is not what the entries under `releases/` give: it differs from this line on. — fix: Restore `CHANGELOG.md` and the entries under `releases/` as `cargo xtask release` wrote them: the command alone writes them, and nobody edits either."
        )]
    };

    assert_eq!(printed(&[entry()], Some(&altered)), at(9));
    assert_eq!(printed(&[entry()], Some(&cut)), at(7));
    assert_eq!(printed(&[entry()], Some(&longer)), at(10));
}
