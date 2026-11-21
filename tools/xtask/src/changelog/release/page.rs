// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGELOG.md`, as the entries give it: the versions newest first, each
//! with its changes grouped by kind.
//!
//! `docs/versioning.md` states the form. A version's heading is `##`, the
//! version, ` - ` and the day. Under it the kinds follow in the order of
//! [`KINDS`], each under `###` and its name; within a kind the changes that
//! break come first, and each part is in the order of the files' names. A
//! change is one line: its text, then the surfaces that it touches, in
//! brackets; one that breaks opens with `**Breaks.**`. A version that
//! gathered no file says so in one line.

use std::fmt::Write as _;

use crate::changelog::form::KINDS;
use crate::changelog::release::entry::{Change, Entry};

/// What opens the page, above the first version.
const TOP: &str = "# Changelog\n\nEach release of importa and what it changed on a surface, newest first. `cargo xtask release` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n";

/// What a version that gathered no file says.
const NONE: &str = "No surface changed.";

/// Returns the page that `entries` give, whatever their order: its top,
/// and each version from the newest to the oldest.
#[must_use]
pub fn page(entries: &[Entry]) -> String {
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_key(|entry| std::cmp::Reverse(entry.version));
    let mut text = TOP.to_owned();
    for entry in sorted {
        let _ = write!(text, "\n## {} - {}\n", entry.version, entry.day);
        if entry.changes.is_empty() {
            let _ = write!(text, "\n{NONE}\n");
        }
        for kind in KINDS {
            let mut of_kind: Vec<&Change> = entry
                .changes
                .iter()
                .filter(|change| change.kind == kind)
                .collect();
            if of_kind.is_empty() {
                continue;
            }
            of_kind.sort_by(|before, after| {
                (!before.breaks, &before.name).cmp(&(!after.breaks, &after.name))
            });
            let _ = write!(text, "\n### {}\n\n", heading(kind));
            for change in of_kind {
                let _ = writeln!(text, "{}", line(change));
            }
        }
    }
    text
}

/// Returns a kind as a heading spells it: its first letter a capital.
fn heading(kind: &str) -> String {
    let mut letters = kind.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// Returns the one line of a change: its text, opened with `**Breaks.**`
/// when it breaks, then its surfaces in brackets, each in backticks.
fn line(change: &Change) -> String {
    let surfaces: Vec<String> = change
        .surfaces
        .iter()
        .map(|name| format!("`{name}`"))
        .collect();
    let breaks = if change.breaks { "**Breaks.** " } else { "" };
    format!("- {breaks}{} [{}]", change.text, surfaces.join(", "))
}

#[cfg(test)]
mod tests {
    use super::page;
    use crate::changelog::release::entry::{Change, Entry};
    use crate::changelog::release::version::Version;

    /// Returns a change of `kind` named `name`, which does not break, names the surface `output.v1` and says `name` as its text.
    fn change(name: &str, kind: &str) -> Change {
        Change {
            name: name.to_owned(),
            kind: kind.to_owned(),
            breaks: false,
            surfaces: vec!["output.v1".to_owned()],
            text: format!("Says {name}."),
        }
    }

    /// Returns the same change as [`change`], which breaks.
    fn breaking(name: &str, kind: &str) -> Change {
        Change {
            breaks: true,
            ..change(name, kind)
        }
    }

    /// Returns the entry of `0.minor.patch`, of `day`, with `changes`.
    fn entry(minor: u64, patch: u64, day: &str, changes: Vec<Change>) -> Entry {
        Entry {
            version: Version {
                major: 0,
                minor,
                patch,
            },
            day: day.to_owned(),
            changes,
        }
    }

    /// The page lists the versions newest first, the kinds in their order, and within a kind the changes that break first.
    ///
    /// Scenario: three entries are given oldest first: `0.9.0` with one change added; `0.9.1`, which gathered no file; and `0.10.0` with a fix, two changes of the kind `changed` of which the one later by name breaks, one removal, and a change that names two surfaces.
    ///
    /// Expected behavior:
    /// - the page is the text written out here, whole: its top, then `0.10.0`, `0.9.1` and `0.9.0`, by number and not by spelling, each under its day;
    /// - under `0.10.0` the kinds come as added, changed, removed, fixed, and under `Changed` the change that breaks comes first, opened with `**Breaks.**`;
    /// - each change is its text and its surfaces in brackets, and `0.9.1` says that no surface changed.
    #[test]
    fn the_page_lists_the_versions_newest_first_and_the_changes_by_kind() {
        let mut two = change("two-surfaces", "added");
        two.surfaces = vec!["importa describe".to_owned(), "output.v1".to_owned()];
        let entries = [
            entry(9, 0, "2026-11-21", vec![change("first", "added")]),
            entry(9, 1, "2026-11-28", Vec::new()),
            entry(
                10,
                0,
                "2026-12-05",
                vec![
                    change("a-fix", "fixed"),
                    change("b-change", "changed"),
                    breaking("c-change", "changed"),
                    breaking("d-removal", "removed"),
                    two,
                ],
            ),
        ];

        assert_eq!(
            page(&entries),
            "# Changelog\n\nEach release of importa and what it changed on a surface, newest first. `cargo xtask release` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n\n## 0.10.0 - 2026-12-05\n\n### Added\n\n- Says two-surfaces. [`importa describe`, `output.v1`]\n\n### Changed\n\n- **Breaks.** Says c-change. [`output.v1`]\n- Says b-change. [`output.v1`]\n\n### Removed\n\n- **Breaks.** Says d-removal. [`output.v1`]\n\n### Fixed\n\n- Says a-fix. [`output.v1`]\n\n## 0.9.1 - 2026-11-28\n\nNo surface changed.\n\n## 0.9.0 - 2026-11-21\n\n### Added\n\n- Says first. [`output.v1`]\n"
        );
    }

    /// Within a kind, the changes that break are in the order of their names, and so are the others.
    ///
    /// Scenario: one entry holds four changes of the kind `changed`, given as `d`, which breaks, `c`, `b`, which breaks, and `a`.
    ///
    /// Expected behavior:
    /// - the lines under `Changed` are `b`, `d`, `a`, `c`: the two that break by name, then the two others by name.
    #[test]
    fn within_a_kind_each_part_is_in_the_order_of_the_names() {
        let entries = [entry(
            1,
            0,
            "2026-11-21",
            vec![
                breaking("d", "changed"),
                change("c", "changed"),
                breaking("b", "changed"),
                change("a", "changed"),
            ],
        )];

        let text = page(&entries);

        let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("- ")).collect();
        assert_eq!(
            lines,
            [
                "- **Breaks.** Says b. [`output.v1`]",
                "- **Breaks.** Says d. [`output.v1`]",
                "- Says a. [`output.v1`]",
                "- Says c. [`output.v1`]",
            ]
        );
    }
}
