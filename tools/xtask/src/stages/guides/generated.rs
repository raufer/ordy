// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one way a hub's generated lines are written: its first line, and its
//! map, between the markers of [`markdown`]. `cargo xtask gen` writes them
//! through the example `hubs`, and `GUIDE-003` reads the same rendering to
//! find a stale one.
//!
//! A hub's first line is its part's own line ([`Source`]), where the part
//! has one. Its map holds one line for each child, the places whose nearest
//! place above is the hub's: ``- [`<child>/`](<child>/AGENTS.md): <line>``,
//! linking the child's hub where it has one, and taking the child's own
//! line, or else the first line of its hub, with its first letter made small
//! where it opens a word of small letters. Text written by hand stands
//! outside the markers.

use crate::context::Context;
use crate::r#gen::command::Mode;
use crate::stages::guides::markdown;
use crate::stages::guides::tree::{HUB, Source, Tree, hub_path};
use crate::system::System;

/// Holds what the hubs' generator reports: one line for each stale hub, and
/// the exit that the lines earn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// `wrote <path>` or `stale <path>` for each stale hub, each path from
    /// the top, in the order of the hubs' folders.
    pub lines: Vec<String>,
    /// `1` when a hub was found stale and not written, else `0`.
    pub exit: u8,
}

/// Writes each stale hub of `tree`, or under [`Mode::Check`] writes nothing,
/// and returns what the generator reports to `cargo xtask gen`.
///
/// # Errors
///
/// Returns what happened, as a sentence's body, when a hub cannot be written.
pub fn report(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
    mode: Mode,
) -> Result<Report, String> {
    let mut lines = Vec::new();
    for (folder, text) in stale(tree) {
        let path = hub_path(&folder);
        match mode {
            Mode::Write => {
                system
                    .write(&context.root.join(&path), &text)
                    .map_err(|why| format!("the hub `{path}` cannot be written: {why}"))?;
                lines.push(format!("wrote {path}"));
            }
            Mode::Check => lines.push(format!("stale {path}")),
        }
    }
    let exit = match mode {
        Mode::Check if !lines.is_empty() => 1,
        Mode::Check | Mode::Write => 0,
    };
    Ok(Report { lines, exit })
}

/// Returns the first line of the hub in `folder` as its part gives it;
/// `None` when the part has no line of its own, and the line is written by
/// hand, or when its source holds no line.
#[must_use]
pub fn first_line<'t>(tree: &'t Tree, folder: &str) -> Option<&'t str> {
    tree.sources.get(folder).and_then(Source::line)
}

/// Returns the lines of the map of the hub in `folder`, one for each child.
#[must_use]
pub fn map(tree: &Tree, folder: &str) -> Vec<String> {
    tree.children(folder)
        .iter()
        .map(|child| {
            let name = if folder.is_empty() {
                child.as_str()
            } else {
                child
                    .strip_prefix(folder)
                    .and_then(|rest| rest.strip_prefix('/'))
                    .unwrap_or(child)
            };
            let shown = if tree.hubs.contains_key(child) {
                format!("- [`{name}/`]({name}/{HUB})")
            } else {
                format!("- `{name}/`")
            };
            let line = first_line(tree, child).or_else(|| hub_line(tree, child));
            match line {
                Some(line) => format!("{shown}: {}", small(line)),
                None => shown,
            }
        })
        .collect()
}

/// Returns the hub in `folder` with its generated lines as the tree gives
/// them, or `None` when they already are. The first line is written where
/// the part has a line of its own, and the map where the hub has a child and
/// its markers close; anything else is `GUIDE-003`'s to report.
#[must_use]
pub fn regenerated(tree: &Tree, folder: &str) -> Option<String> {
    let text = tree.hubs.get(folder)?;
    let mut now = text.clone();
    if let Some(line) = first_line(tree, folder) {
        now = with_first_line(&now, line);
    }
    let lines = map(tree, folder);
    if !lines.is_empty() {
        now = markdown::rewritten(&now, &lines).unwrap_or(now);
    }
    (now != *text).then_some(now)
}

/// Returns each hub with a class whose generated lines are stale, by its
/// folder, with its text as `cargo xtask gen` writes it.
#[must_use]
pub fn stale(tree: &Tree) -> Vec<(String, String)> {
    tree.hubs
        .keys()
        .filter(|folder| tree.class(folder).is_some())
        .filter_map(|folder| regenerated(tree, folder).map(|text| (folder.clone(), text)))
        .collect()
}

/// `text` with `line` as its first line, and the rest as it was.
fn with_first_line(text: &str, line: &str) -> String {
    match text.split_once('\n') {
        Some((_, rest)) => format!("{line}\n{rest}"),
        None => format!("{line}\n"),
    }
}

/// The first line of the hub in `folder`, where it has text.
fn hub_line<'t>(tree: &'t Tree, folder: &str) -> Option<&'t str> {
    tree.hubs
        .get(folder)?
        .lines()
        .next()
        .filter(|line| !line.trim().is_empty())
}

/// `line` with its first letter made small where it opens a word of small
/// letters, so that it reads after a colon: `The x` gives `the x`, `A y`
/// gives `a y`, and `API` stays.
fn small(line: &str) -> String {
    let mut chars = line.chars();
    let (Some(first), second) = (chars.next(), line.chars().nth(1)) else {
        return line.to_owned();
    };
    if second.is_some_and(|c| c.is_uppercase() || c.is_ascii_digit()) {
        return line.to_owned();
    }
    first.to_lowercase().chain(chars).collect()
}

#[cfg(test)]
mod tests {
    use super::{Report, first_line, map, regenerated, report, small, stale};
    use crate::r#gen::command::Mode;
    use crate::stages::guides::stub::{Stub, context};
    use crate::stages::guides::tree::{Source, Tree};

    fn tree() -> Tree {
        let mut tree = Tree {
            crates: ["crates/formats", "crates/faces/cli", "tools/xtask"]
                .map(str::to_owned)
                .to_vec(),
            ..Tree::default()
        };
        let hubs = [
            (
                "",
                "Root.\n\n## Map\n\n<!-- begin generated map -->\n- old\n<!-- end generated map -->\n",
            ),
            ("crates", "The Rust workspace: every crate.\n"),
            ("crates/faces", "Old.\nThe row.\n"),
            ("crates/formats", "The published language.\n"),
            ("tools", "The tools.\n"),
            ("docs/spec", "A hub with no class.\n"),
        ];
        for (folder, text) in hubs {
            tree.hubs.insert(folder.to_owned(), text.to_owned());
        }
        for owed in ["crates/faces/cli", "tools/xtask"] {
            tree.owed.insert(owed.to_owned());
        }
        tree.sources.insert(
            "crates/faces".to_owned(),
            Source::Says("What a caller meets.".to_owned()),
        );
        tree.sources.insert(
            "crates/formats".to_owned(),
            Source::Doc {
                file: "crates/formats/src/lib.rs".to_owned(),
                line: Some("The published language.".to_owned()),
            },
        );
        tree.sources.insert(
            "crates/faces/cli".to_owned(),
            Source::Doc {
                file: "crates/faces/cli/src/lib.rs".to_owned(),
                line: None,
            },
        );
        tree.rank.insert("crates/faces".to_owned(), 1);
        tree.rank.insert("crates/formats".to_owned(), 3);
        tree
    }

    /// A map's line links a child's hub and takes the child's own line, or else its hub's first line.
    ///
    /// Scenario: a tree whose root holds `crates` and `tools`, each with a hub written by hand; `crates` holds the row `faces`, whose line is the map's, and the crate `formats`, whose line is its doc text's; `faces` holds `cli` and `tools` holds `xtask`, each with no hub, and `cli` with no line.
    ///
    /// Expected behavior:
    /// - the root's map links each member's hub and takes the hub's first line, its first letter made small;
    /// - the map of `crates` takes each child's own line, in the map's order;
    /// - a child with no hub is named without a link, and one with no line without a line;
    /// - a folder that holds no part has no line at all.
    #[test]
    fn a_map_line_links_a_child_s_hub_and_takes_its_own_line_or_its_hub_s() {
        let tree = tree();

        assert_eq!(
            map(&tree, ""),
            [
                "- [`crates/`](crates/AGENTS.md): the Rust workspace: every crate.",
                "- [`tools/`](tools/AGENTS.md): the tools.",
            ]
        );
        assert_eq!(
            map(&tree, "crates"),
            [
                "- [`faces/`](faces/AGENTS.md): what a caller meets.",
                "- [`formats/`](formats/AGENTS.md): the published language.",
            ]
        );
        assert_eq!(map(&tree, "crates/faces"), ["- `cli/`"]);
        assert_eq!(map(&tree, "tools"), ["- `xtask/`"]);
        assert_eq!(map(&tree, "crates/formats"), Vec::<String>::new());
    }

    /// A hub's first line is its part's own line, and a part with no source, or a source with no line, gives none.
    ///
    /// Scenario: the row `faces`, whose line is the map's; `cli`, whose file has no doc line; and `crates`, a member.
    ///
    /// Expected behavior:
    /// - the row's first line is its `says` line;
    /// - the crate with no doc line, and the member, have none.
    #[test]
    fn a_hub_s_first_line_is_its_part_s_own_line() {
        let tree = tree();

        assert_eq!(
            first_line(&tree, "crates/faces"),
            Some("What a caller meets.")
        );
        assert_eq!(first_line(&tree, "crates/faces/cli"), None);
        assert_eq!(first_line(&tree, "crates"), None);
    }

    /// Only the first line and the lines between the markers are rewritten.
    ///
    /// Scenario: the row's hub holds a first line that is not its part's; the root's map holds one line written by hand; `crates` has children and no markers; `formats` already holds its line; a hub of one line with no line break holds another line than its part's.
    ///
    /// Expected behavior:
    /// - the row's hub gets its part's line, and keeps its second line;
    /// - the root's map gets its two lines, and the rest stays;
    /// - a hub with no markers, and one that is current, are not rewritten, and a folder with no hub gives nothing to write;
    /// - the hub of one line gets its part's line and a line break.
    #[test]
    fn only_the_first_line_and_the_map_are_rewritten() {
        let mut tree = tree();

        assert_eq!(
            regenerated(&tree, "crates/faces").as_deref(),
            Some("What a caller meets.\nThe row.\n")
        );
        assert_eq!(
            regenerated(&tree, "").as_deref(),
            Some(
                "Root.\n\n## Map\n\n<!-- begin generated map -->\n- [`crates/`](crates/AGENTS.md): the Rust workspace: every crate.\n- [`tools/`](tools/AGENTS.md): the tools.\n<!-- end generated map -->\n"
            )
        );
        assert_eq!(regenerated(&tree, "crates"), None);
        assert_eq!(regenerated(&tree, "crates/formats"), None);
        assert_eq!(regenerated(&tree, "crates/utils"), None);
        tree.hubs
            .insert("crates/formats".to_owned(), "Old".to_owned());
        assert_eq!(
            regenerated(&tree, "crates/formats").as_deref(),
            Some("The published language.\n")
        );
    }

    /// The stale hubs are those with a class whose generated lines differ, each with the text that `gen` writes.
    ///
    /// Scenario: the same tree, where the root's map and the row's first line are stale, and a hub with no class holds anything.
    ///
    /// Expected behavior:
    /// - the root and the row are stale, in the order of their folders;
    /// - the hub with no class is not, whatever it holds.
    #[test]
    fn the_stale_hubs_are_those_with_a_class_whose_generated_lines_differ() {
        let tree = tree();

        let folders: Vec<String> = stale(&tree).into_iter().map(|(folder, _)| folder).collect();

        assert_eq!(folders, ["", "crates/faces"]);
    }

    /// The generator names each stale hub under `--check`, and writes each with no mode, and its exit says whether a stale one stands.
    ///
    /// Scenario: a tree where the root's map and the row's first line are stale; then a tree where nothing is; then the stale tree on a machine that refuses every write.
    ///
    /// Expected behavior:
    /// - asked to check, it names both hubs as stale, in the order of their folders, and its exit is `1`;
    /// - asked to write, it reports both as written, and its exit is `0`;
    /// - with nothing stale it reports no line, and its exit is `0` either way;
    /// - a hub that cannot be written is an error that names the hub and the system's reason;
    /// - asked to check on a machine that refuses every write, it writes nothing, and its exit is `1`.
    #[test]
    fn the_generator_names_each_stale_hub_or_writes_it() {
        let stale_tree = tree();
        let mut fresh = Tree::default();
        fresh.hubs.insert(String::new(), "Root.\n".to_owned());
        let asked = |tree: &Tree, mode: Mode| report(tree, &context(), &Stub::default(), mode);
        let lines = |lines: &[&str]| lines.iter().map(|line| (*line).to_owned()).collect();

        assert_eq!(
            asked(&stale_tree, Mode::Check),
            Ok(Report {
                lines: lines(&["stale AGENTS.md", "stale crates/faces/AGENTS.md"]),
                exit: 1
            })
        );
        assert_eq!(
            asked(&stale_tree, Mode::Write),
            Ok(Report {
                lines: lines(&["wrote AGENTS.md", "wrote crates/faces/AGENTS.md"]),
                exit: 0
            })
        );
        for mode in [Mode::Check, Mode::Write] {
            assert_eq!(
                asked(&fresh, mode),
                Ok(Report {
                    lines: Vec::new(),
                    exit: 0
                })
            );
        }
        let read_only = Stub {
            read_only: true,
            ..Stub::default()
        };
        assert_eq!(
            report(&stale_tree, &context(), &read_only, Mode::Write),
            Err("the hub `AGENTS.md` cannot be written: Read-only file system".to_owned())
        );
        assert_eq!(
            report(&stale_tree, &context(), &read_only, Mode::Check).map(|report| report.exit),
            Ok(1)
        );
    }

    /// The generator writes no map where a folder holds no part, no hub that has no class, and no line taken from a hub that opens with an empty line.
    ///
    /// Scenario: the hub of `formats`, whose folder holds no part, carries markers with a line written by hand between them. A hub with no class stands in `docs/spec`, and a line is given for its folder all the same. The hub of `tools` opens with an empty line.
    ///
    /// Expected behavior:
    /// - the hub of `formats` is not rewritten: its markers are a finding of `GUIDE-003`, and their lines stay;
    /// - the hub with no class is not among the stale hubs, though its first line is not the line given;
    /// - the root's map names `tools/` with its link and no line after it.
    #[test]
    fn the_generator_writes_no_empty_map_no_hub_without_a_class_and_no_empty_line() {
        let mut tree = tree();
        tree.hubs.insert(
            "crates/formats".to_owned(),
            "The published language.\n\n## Map\n\n<!-- begin generated map -->\n- by hand\n<!-- end generated map -->\n".to_owned(),
        );
        tree.sources.insert(
            "docs/spec".to_owned(),
            Source::Says("The pages.".to_owned()),
        );
        tree.hubs
            .insert("tools".to_owned(), "\nThe tools.\n".to_owned());

        assert_eq!(regenerated(&tree, "crates/formats"), None);
        assert_eq!(
            regenerated(&tree, "docs/spec").as_deref(),
            Some("The pages.\n")
        );
        let folders: Vec<String> = stale(&tree).into_iter().map(|(folder, _)| folder).collect();
        assert_eq!(folders, ["", "crates/faces"]);
        assert_eq!(
            map(&tree, ""),
            [
                "- [`crates/`](crates/AGENTS.md): the Rust workspace: every crate.",
                "- [`tools/`](tools/AGENTS.md)",
            ]
        );
    }

    /// A first letter is made small only where it opens a word of small letters.
    ///
    /// Scenario: lines that open with a word, with a one-letter word, with capitals, with a capital and a digit, with a code span, and an empty line and a line of one letter.
    ///
    /// Expected behavior:
    /// - `The` and `A` are made small;
    /// - `API`, `A2A` and a code span stay;
    /// - an empty line stays empty, and one letter is made small.
    #[test]
    fn a_first_letter_is_made_small_only_where_it_opens_a_word_of_small_letters() {
        assert_eq!(small("The program"), "the program");
        assert_eq!(small("A reference"), "a reference");
        assert_eq!(small("API calls"), "API calls");
        assert_eq!(small("A2A's metadata"), "A2A's metadata");
        assert_eq!(small("`xtask` runs"), "`xtask` runs");
        assert_eq!(small(""), "");
        assert_eq!(small("X"), "x");
    }
}
