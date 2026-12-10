// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGELOG.md` held to the entries: the page that agrees, the page with
//! no entry, the page that is missing, and the page that differs.

use super::{held, patches, program};
use crate::changelog::release::entry::{Change, Entry};
use crate::changelog::release::version::Version;

/// Returns the entry of `0.1.0`, of 21 November 2026, with one change added.
fn entry() -> Entry {
    Entry {
        version: Version {
            major: 0,
            minor: 1,
            patch: 0,
            alpha: None,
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
const PAGE: &str = "# Changelog\n\nEach release of ordy and what it changed on a surface, newest first. `cargo xtask gen` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n\n## 0.1.0 - 2026-11-21\n\n### Added\n\n- The line is printed. [`output.v1`]\n";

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
            "[CHANGE-003] CHANGELOG.md:1: `CHANGELOG.md` exists, and no release's entry is under `releases/`. — fix: Remove `CHANGELOG.md`: it is written from the releases' entries, and there is none."
        ]
    );
}

/// An entry with no page is a finding at the page.
///
/// Scenario: the tree holds the entry of `0.1.0`, and no page that reads.
///
/// Expected behavior:
/// - one `CHANGE-003` finding at line 1 of `CHANGELOG.md`, which says that the page is missing and that the entries give one, and whose fix is to run `cargo xtask gen`.
#[test]
fn an_entry_with_no_page_is_a_finding_at_the_page() {
    assert_eq!(
        printed(&[entry()], None),
        [
            "[CHANGE-003] CHANGELOG.md:1: `CHANGELOG.md` is missing, or is not UTF-8 text, and the entries under `releases/` give one. — fix: Run `cargo xtask gen`, which writes `CHANGELOG.md` again from the entries; nobody edits it."
        ]
    );
}

/// A page that differs from what the entries give is a finding at the first line that differs.
///
/// Scenario: the page of the entry of `0.1.0` is held to that entry with one word of its change's line altered, at line 9; then cut short after its heading, so that it ends at line 6; then with a line added after its last; then without its last line feed; then with a blank line after its last.
///
/// Expected behavior:
/// - the first is one `CHANGE-003` finding at line 9 of `CHANGELOG.md`, which says that the page is not what the entries give, and whose fix is to run `cargo xtask gen`;
/// - the second is one at line 7, the first line that the page lacks;
/// - the third is one at line 10, the line that the entries do not give;
/// - the fourth, which differs in its last byte alone, is one at line 10, and so is the fifth.
#[test]
fn a_page_that_differs_is_a_finding_at_the_first_line_that_differs() {
    let altered = PAGE.replace("is printed", "was printed");
    let cut = PAGE.replace("### Added\n\n- The line is printed. [`output.v1`]\n", "");
    let longer = format!("{PAGE}- One more line.\n");
    let at = |line: u32| {
        vec![format!(
            "[CHANGE-003] CHANGELOG.md:{line}: `CHANGELOG.md` is not what the entries under `releases/` give: it differs from this line on. — fix: Run `cargo xtask gen`, which writes `CHANGELOG.md` again from the entries; nobody edits it."
        )]
    };

    assert_eq!(printed(&[entry()], Some(&altered)), at(9));
    assert_eq!(printed(&[entry()], Some(&cut)), at(7));
    assert_eq!(printed(&[entry()], Some(&longer)), at(10));
    assert_eq!(printed(&[entry()], Some(PAGE.trim_end())), at(10));
    assert_eq!(printed(&[entry()], Some(&format!("{PAGE}\n"))), at(10));
}

/// Returns the entry of `0.minor.patch` with one change named `name`, which breaks.
fn breaking(minor: u64, patch: u64, name: &str) -> Entry {
    let mut entry = entry();
    entry.version = Version {
        major: 0,
        minor,
        patch,
        alpha: None,
    };
    for change in &mut entry.changes {
        name.clone_into(&mut change.name);
        change.breaks = true;
    }
    entry
}

/// An entry that is a patch above the entry before it holds no change that breaks.
///
/// Scenario: three sets of entries are judged, each given newest first: `0.1.0` and a `0.1.1` whose change `drop` breaks; `0.1.0` and a `0.2.0` whose change breaks; and a `0.1.0` whose change breaks, alone.
///
/// Expected behavior:
/// - the first is one `CHANGE-003` finding at `releases/0.1.1.toml`, which names the entry before it and the change;
/// - the second gives none: a minor may break;
/// - the third gives none: the first entry has none before it.
#[test]
fn a_patch_s_entry_holds_no_change_that_breaks() {
    assert_eq!(
        patches(&[breaking(1, 1, "drop"), entry()])
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [
            "[CHANGE-003] releases/0.1.1.toml:1: The entry of `0.1.1` is a patch above `0.1.0`, and its change `drop` states `breaks = true`. — fix: Release what breaks in a minor: `cargo xtask release` numbers one when a waiting file states `breaks = true`. An entry that its release wrote is restored as it was."
        ]
    );
    assert_eq!(patches(&[breaking(2, 0, "drop"), entry()]), Vec::new());
    assert_eq!(patches(&[breaking(1, 0, "drop")]), Vec::new());
}

/// The release before an entry is the newest one below it that is no alpha: a release above its own alphas alone may break, and an alpha of a patch may not.
///
/// Scenario: four sets of entries are judged: `0.1.0-alpha.1` and a `0.1.0` whose change breaks; `0.1.0-alpha.1` and a `0.1.0-alpha.2` whose change breaks; `0.1.0` and a `0.1.1-alpha.1` whose change `drop` breaks; and `0.1.0`, `0.1.1-alpha.1` and a `0.1.1` whose change `drop` breaks.
///
/// Expected behavior:
/// - the first two give none: no release that is no alpha is below them;
/// - the third is one `CHANGE-003` finding at `releases/0.1.1-alpha.1.toml`, which names `0.1.0` as the release that it is a patch above;
/// - the fourth is one at `releases/0.1.1.toml`, which names `0.1.0` and not the alpha between them.
#[test]
fn the_release_before_an_entry_is_the_newest_below_it_that_is_no_alpha() {
    let alpha = |minor: u64, patch: u64, number: u64, breaks: bool| {
        let mut entry = breaking(minor, patch, "drop");
        entry.version.alpha = Some(number);
        for change in &mut entry.changes {
            change.breaks = breaks;
        }
        entry
    };
    let lines = |entries: &[Entry]| {
        patches(entries)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    let fix = "Release what breaks in a minor: `cargo xtask release` numbers one when a waiting file states `breaks = true`. An entry that its release wrote is restored as it was.";

    assert_eq!(
        lines(&[alpha(1, 0, 1, false), breaking(1, 0, "drop")]),
        Vec::<String>::new()
    );
    assert_eq!(
        lines(&[alpha(1, 0, 1, false), alpha(1, 0, 2, true)]),
        Vec::<String>::new()
    );
    assert_eq!(
        lines(&[entry(), alpha(1, 1, 1, true)]),
        [format!(
            "[CHANGE-003] releases/0.1.1-alpha.1.toml:1: The entry of `0.1.1-alpha.1` is a patch above `0.1.0`, and its change `drop` states `breaks = true`. — fix: {fix}"
        )]
    );
    assert_eq!(
        lines(&[entry(), alpha(1, 1, 1, false), breaking(1, 1, "drop")]),
        [format!(
            "[CHANGE-003] releases/0.1.1.toml:1: The entry of `0.1.1` is a patch above `0.1.0`, and its change `drop` states `breaks = true`. — fix: {fix}"
        )]
    );
}

/// The release that a patch is judged against is the newest of the releases below it, and not an older one of another minor.
///
/// Scenario: the entries `0.1.0`, `0.2.0`, which does not break, and a `0.2.1` whose change `drop` breaks are judged, given in that order and then newest first.
///
/// Expected behavior:
/// - each is one `CHANGE-003` finding at `releases/0.2.1.toml`, which names `0.2.0` as the release that it is a patch above: judged against `0.1.0`, `0.2.1` would be a minor above it, and found nothing.
#[test]
fn a_patch_is_judged_against_the_newest_of_the_releases_below_it() {
    let mut minor = breaking(2, 0, "add");
    for change in &mut minor.changes {
        change.breaks = false;
    }
    let found = [
        "[CHANGE-003] releases/0.2.1.toml:1: The entry of `0.2.1` is a patch above `0.2.0`, and its change `drop` states `breaks = true`. — fix: Release what breaks in a minor: `cargo xtask release` numbers one when a waiting file states `breaks = true`. An entry that its release wrote is restored as it was.",
    ];
    let lines = |entries: &[Entry]| {
        patches(entries)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };

    assert_eq!(
        lines(&[entry(), minor.clone(), breaking(2, 1, "drop")]),
        found
    );
    assert_eq!(lines(&[breaking(2, 1, "drop"), minor, entry()]), found);
}

/// A patch's change that breaks is found wherever it stands in its entry.
///
/// Scenario: the entries are `0.1.0` and a `0.1.1` with two changes, `a-note`, which does not break, and `b-drop`, which does, in that order.
///
/// Expected behavior:
/// - one `CHANGE-003` finding at `releases/0.1.1.toml`, which names the second change, `b-drop`.
#[test]
fn a_patch_s_change_that_breaks_is_found_wherever_it_stands_in_its_entry() {
    let mut patch = breaking(1, 1, "b-drop");
    let mut first = patch.changes[0].clone();
    "a-note".clone_into(&mut first.name);
    first.breaks = false;
    patch.changes.insert(0, first);

    let found: Vec<String> = patches(&[entry(), patch])
        .iter()
        .map(|finding| finding.message.clone())
        .collect();

    assert_eq!(
        found,
        [
            "The entry of `0.1.1` is a patch above `0.1.0`, and its change `b-drop` states `breaks = true`."
        ]
    );
}

/// With an entry, the program's version is the newest entry's.
///
/// Scenario: the entries are `0.1.0` and `0.2.0`, and the program's manifest states its version at line 5 of `Cargo.toml`. The program is at `0.2.0`; then at `0.1.0`; then at `0.3.0`. Last, there is no entry and the program is at `0.3.0`.
///
/// Expected behavior:
/// - at `0.2.0` there is no finding;
/// - at `0.1.0` there is one `CHANGE-003` finding at line 5 of the manifest, which names both versions, and at `0.3.0` one of the same form;
/// - with no entry there is none.
#[test]
fn with_an_entry_the_program_s_version_is_the_newest_entry_s() {
    let entries = [breaking(2, 0, "drop"), entry()];
    let at = |minor: u64| Version {
        major: 0,
        minor,
        patch: 0,
        alpha: None,
    };
    let found = |minor: u64| {
        program(&entries, at(minor), ("Cargo.toml", 5)).map(|finding| finding.to_string())
    };
    let finding = |stated: &str| {
        Some(format!(
            "[CHANGE-003] Cargo.toml:5: The program is at `{stated}`, and the newest release's entry is of `0.2.0`. — fix: State `0.2.0` as the program's version: `cargo xtask release` raises it with the entry, and a run of it that failed says how to restore the tree."
        ))
    };

    assert_eq!(found(2), None);
    assert_eq!(found(1), finding("0.1.0"));
    assert_eq!(found(3), finding("0.3.0"));
    assert_eq!(program(&[], at(3), ("Cargo.toml", 5)), None);
}
