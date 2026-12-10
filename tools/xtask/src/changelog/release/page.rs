// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGELOG.md`, as the entries give it: the versions newest first, each
//! with its changes grouped by kind. It is a generated file: `cargo xtask
//! gen` writes it through the example `changelog`, `cargo xtask release`
//! through the same writer ([`write()`]), and `CHANGE-003` reads the same
//! text to find a stale one.
//!
//! `docs/versioning.md` states the form. A version's heading is `##`, the
//! version, ` - ` and the day. Under it the kinds follow in the order of
//! [`KINDS`], each under `###` and its name; within a kind the changes that
//! break come first, and each part is in the order of the files' names. A
//! change is one line: its text, then the surfaces that it touches, in
//! brackets; one that breaks opens with `**Breaks.**`. An alpha says under
//! its heading, in one line, that it is one and what it promises, and a
//! version that gathered no file says so in one line.
//!
//! The page shows a change's text, and the text makes nothing of the page
//! ([`shown`]): a code span in backticks stays as it was written, and
//! outside one each character that opens a construct of Markdown is
//! escaped, so that no text gives the page a heading, a link, an emphasis
//! or a piece of HTML, and none spells the mark of a change that breaks.
//! A bare address, which a renderer links whatever is escaped, is refused
//! where the text is written ([`crate::changelog::text::address`]).
//! A surface's name is a code span, whatever backticks it holds.

use std::fmt::Write as _;
use std::path::Path;

use crate::changelog::form::KINDS;
use crate::changelog::release::entry::{Change, Entry};
use crate::changelog::release::held;
use crate::changelog::text::{Piece, pieces};
use crate::r#gen::command::Mode;
use crate::stages::guides::generated::Report;
use crate::system::System;

/// The page that the entries give, from the root.
pub const PAGE: &str = "CHANGELOG.md";

/// What opens the page, above the first version.
const TOP: &str = "# Changelog\n\nEach release of ordy and what it changed on a surface, newest first. `cargo xtask gen` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n";

/// What a version that gathered no file says.
const NONE: &str = "No surface changed.";

/// What an alpha says under its heading.
const ALPHA: &str = "An alpha: it promises nothing beyond what its reference pages state, and every surface is in preview.";

/// The characters that open a construct of Markdown wherever they stand.
const OPENING: [char; 11] = ['\\', '*', '_', '[', ']', '<', '>', '&', '#', '|', '~'];

/// Returns the page that `entries` give, whatever their order: its top,
/// and each version from the newest to the oldest.
#[must_use]
pub fn page(entries: &[Entry]) -> String {
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_key(|entry| std::cmp::Reverse(entry.version));
    let mut text = TOP.to_owned();
    for entry in sorted {
        let _ = write!(text, "\n## {} - {}\n", entry.version, entry.day);
        if entry.version.alpha.is_some() {
            let _ = write!(text, "\n{ALPHA}\n");
        }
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

/// Returns `text` as Markdown that shows it and makes nothing else: with no
/// white space at its ends, each code span as it was written, and outside
/// one each character that opens a construct of Markdown wherever it
/// stands, and each backtick, escaped. What could
/// open a list at the start of the text, `-`, `+`, or digits before `.` or
/// `)`, is escaped there too.
#[must_use]
pub fn shown(text: &str) -> String {
    let text = text.trim();
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    let mut shown = String::new();
    let mut at = 0;
    for piece in pieces(text) {
        match piece {
            Piece::Code(span) => {
                shown.push_str(span);
                at += span.len();
            }
            Piece::Ticks(ticks) => {
                shown.push_str(&"\\`".repeat(ticks.len()));
                at += ticks.len();
            }
            Piece::Prose(prose) => {
                for character in prose.chars() {
                    let list = (at == 0 && matches!(character, '-' | '+'))
                        || (digits > 0 && at == digits && matches!(character, '.' | ')'));
                    if list || OPENING.contains(&character) {
                        shown.push('\\');
                    }
                    shown.push(character);
                    at += character.len_utf8();
                }
            }
        }
    }
    shown
}

/// Returns `name` as a code span: between single backticks, or, where the
/// name holds backticks, between a run one longer than its longest, with a
/// space on each side.
fn code(name: &str) -> String {
    let longest = name
        .split(|character| character != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    if longest == 0 {
        format!("`{name}`")
    } else {
        let fence = "`".repeat(longest + 1);
        format!("{fence} {name} {fence}")
    }
}

/// Returns the one line of a change: its text as [`shown`] gives it, opened
/// with `**Breaks.**` when it breaks, then its surfaces in brackets, each a
/// code span.
fn line(change: &Change) -> String {
    let surfaces: Vec<String> = change.surfaces.iter().map(|name| code(name)).collect();
    let breaks = if change.breaks { "**Breaks.** " } else { "" };
    format!(
        "- {breaks}{} [{}]",
        shown(&change.text),
        surfaces.join(", ")
    )
}

/// Writes `CHANGELOG.md` at `root` as `entries` give it, where the tree's
/// is another text or none. Returns whether it wrote.
///
/// # Errors
///
/// Returns what happened, as a sentence's body, when the page is a
/// symbolic link, through which nothing is written, or cannot be written.
pub fn write(root: &Path, system: &dyn System, entries: &[Entry]) -> Result<bool, String> {
    let path = root.join(PAGE);
    if system.is_link(&path) {
        return Err(format!(
            "`{PAGE}` is a symbolic link, and nothing is written through a link"
        ));
    }
    let given = page(entries);
    if system.read(&path).is_ok_and(|committed| committed == given) {
        return Ok(false);
    }
    system
        .write(&path, &given)
        .map_err(|why| format!("`{PAGE}` could not be written: {why}"))?;
    Ok(true)
}

/// Writes `CHANGELOG.md` at `root` from the entries under `releases/`, or
/// under [`Mode::Check`] writes nothing, and returns what the generator
/// reports to `cargo xtask gen`: `wrote` or `stale` and the page's path
/// when the tree's page is not what the entries give, and nothing when it
/// is, or when there is no entry.
///
/// # Errors
///
/// Returns what happened, as a sentence's body, when an entry does not
/// read, or when the page cannot be written.
pub fn report(root: &Path, system: &dyn System, mode: Mode) -> Result<Report, String> {
    let (entries, faults) = held::gathered(root, system);
    if let Some(fault) = faults.first() {
        return Err(format!(
            "the entry `{}` does not read, so `{PAGE}` is not written: {}",
            fault.path, fault.message
        ));
    }
    let mut lines = Vec::new();
    let mut exit = 0;
    if !entries.is_empty() {
        match mode {
            Mode::Write => {
                if write(root, system, &entries)? {
                    lines.push(format!("wrote {PAGE}"));
                }
            }
            Mode::Check => {
                let given = page(&entries);
                if !system
                    .read(&root.join(PAGE))
                    .is_ok_and(|committed| committed == given)
                {
                    lines.push(format!("stale {PAGE}"));
                    exit = 1;
                }
            }
        }
    }
    Ok(Report { lines, exit })
}

#[cfg(test)]
mod tests {
    use pulldown_cmark::{Event, Options, Parser};

    use super::{code, page, shown};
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
                alpha: None,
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
        two.surfaces = vec!["ordy describe".to_owned(), "output.v1".to_owned()];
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
            "# Changelog\n\nEach release of ordy and what it changed on a surface, newest first. `cargo xtask gen` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n\n## 0.10.0 - 2026-12-05\n\n### Added\n\n- Says two-surfaces. [`ordy describe`, `output.v1`]\n\n### Changed\n\n- **Breaks.** Says c-change. [`output.v1`]\n- Says b-change. [`output.v1`]\n\n### Removed\n\n- **Breaks.** Says d-removal. [`output.v1`]\n\n### Fixed\n\n- Says a-fix. [`output.v1`]\n\n## 0.9.1 - 2026-11-28\n\nNo surface changed.\n\n## 0.9.0 - 2026-11-21\n\n### Added\n\n- Says first. [`output.v1`]\n"
        );
    }

    /// An alpha says under its heading that it is one and what it promises, and a release does not.
    ///
    /// Scenario: two entries are given: `0.1.0-alpha.1` with one change added, and `0.1.0`, which gathered no file.
    ///
    /// Expected behavior:
    /// - the page is the text written out here: `0.1.0` above its alpha, and under the alpha's heading, before its changes, the line that says what an alpha promises.
    #[test]
    fn an_alpha_says_under_its_heading_what_it_promises() {
        let mut alpha = entry(1, 0, "2026-12-10", vec![change("first", "added")]);
        alpha.version.alpha = Some(1);
        let entries = [alpha, entry(1, 0, "2026-12-17", Vec::new())];

        assert_eq!(
            page(&entries),
            "# Changelog\n\nEach release of ordy and what it changed on a surface, newest first. `cargo xtask gen` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n\n## 0.1.0 - 2026-12-17\n\nNo surface changed.\n\n## 0.1.0-alpha.1 - 2026-12-10\n\nAn alpha: it promises nothing beyond what its reference pages state, and every surface is in preview.\n\n### Added\n\n- Says first. [`output.v1`]\n"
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
    /// A text is shown as it was written where it holds nothing of Markdown's, and with each opening character escaped where it does.
    ///
    /// Scenario: ten texts are given as Markdown: a plain sentence with spaces at its ends; one with a code span; one with every opening character; one with a code span that holds four opening characters; one with an unclosed backtick; one with a code span of two backticks that holds one; one that opens with `-`; one that opens with `+`; one that opens with `12.`; one that opens with `3)`.
    ///
    /// Expected behavior:
    /// - the plain sentence is itself, without the spaces at its ends, and the one with a code span is itself;
    /// - each opening character, and the unclosed backtick, gains a backslash before it;
    /// - the code span that holds opening characters stays as written, and so does the code span of two backticks;
    /// - the `-`, the `+`, the `.` after `12` and the `)` after `3` each gain a backslash, and a `.` or a `-` later in a text gains none.
    #[test]
    fn a_text_is_shown_as_written_with_each_opening_character_escaped() {
        assert_eq!(shown("  The line is printed.  "), "The line is printed.");
        assert_eq!(
            shown("`ordy describe` prints the tree."),
            "`ordy describe` prints the tree."
        );
        assert_eq!(
            shown("a \\ * _ [ ] < > & # | ~ b"),
            "a \\\\ \\* \\_ \\[ \\] \\< \\> \\& \\# \\| \\~ b"
        );
        assert_eq!(
            shown("Run `a*b_c <d> [e]` now."),
            "Run `a*b_c <d> [e]` now."
        );
        assert_eq!(shown("An odd ` tick."), "An odd \\` tick.");
        assert_eq!(shown("See ``a ` b`` here."), "See ``a ` b`` here.");
        assert_eq!(shown("- not a list."), "\\- not a list.");
        assert_eq!(shown("+ not a list."), "\\+ not a list.");
        assert_eq!(
            shown("12. not a list - 1. later."),
            "12\\. not a list - 1. later."
        );
        assert_eq!(shown("3) not a list."), "3\\) not a list.");
    }

    /// A surface's name is a code span, whatever backticks it holds.
    ///
    /// Scenario: three names are written as code spans: `output.v1`; a name that holds one backtick; a name that holds a run of two.
    ///
    /// Expected behavior:
    /// - the first is between single backticks;
    /// - the second is between runs of two, and the third between runs of three, each with a space on each side.
    #[test]
    fn a_surface_s_name_is_a_code_span_whatever_backticks_it_holds() {
        assert_eq!(code("output.v1"), "`output.v1`");
        assert_eq!(code("a`b"), "`` a`b ``");
        assert_eq!(code("a``b`c"), "``` a``b`c ```");
    }

    /// Returns what a reader of Markdown makes of the page of one release with one change that says `text`: each construct that it reads but text and code spans, and the text of the change's line.
    fn read(text: &str) -> (Vec<String>, String) {
        let mut said = change("one", "fixed");
        text.clone_into(&mut said.text);
        let page = page(&[entry(1, 0, "2026-11-21", vec![said])]);
        let mut constructs = Vec::new();
        let mut line = String::new();
        let mut item = false;
        for event in Parser::new_ext(&page, Options::empty()) {
            if let Event::Text(words) | Event::Code(words) = &event {
                if item {
                    line.push_str(words);
                }
            } else {
                let construct = format!("{event:?}");
                item = match construct.as_str() {
                    "Start(Item)" => true,
                    "End(Item)" => false,
                    _ => item,
                };
                constructs.push(construct);
            }
        }
        (constructs, line)
    }

    /// No text gives the page a construct of Markdown: a reader of Markdown reads the same page whatever a change's text holds.
    ///
    /// Scenario: the page of one release with one change is read by the Markdown parser that reads the hubs, once for a plain text and once for each of thirteen texts that hold Markdown's own marks: the mark of a change that breaks, an emphasis, a heading, a second-level heading after a line of its own kind, a link, a link's definition, an image, a piece of HTML, an entity, a block quote, a list, a numbered list, and a fence of tildes.
    ///
    /// Expected behavior:
    /// - the constructs that the parser reads are the same for each text as for the plain one, which opens seven: the page's three headings, its top's paragraph with its one link, and one list of one item;
    /// - the text of the change's line is the text as it was written, then its surface in brackets.
    #[test]
    fn no_text_gives_the_page_a_construct_of_markdown() {
        let (plain, line) = read("The line is printed.");
        assert_eq!(line, "The line is printed. [output.v1]");
        assert_eq!(
            plain
                .iter()
                .filter(|construct| construct.starts_with("Start("))
                .count(),
            7
        );

        for text in [
            "**Breaks.** The line loses a field.",
            "A *loud* and _louder_ word.",
            "# A heading.",
            "## 9.9.9 - 2026-01-01",
            "See [the page](https://example.org).",
            "[label]: https://example.org",
            "An ![image](a.png).",
            "A <b>bold</b> <script>word</script>.",
            "An &amp; and a &#35;.",
            "> a quote.",
            "- a list.",
            "1. a numbered list.",
            "~~~ a fence.",
        ] {
            let (constructs, line) = read(text);

            assert_eq!(constructs, plain, "{text}");
            assert_eq!(line, format!("{text} [output.v1]"));
        }
    }
}
