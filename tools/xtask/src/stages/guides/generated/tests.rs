// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the hubs' generator writes: a map's lines, a hub's first line, which
//! hubs are stale, and what it reports to `cargo xtask gen`.

use super::{Report, first_line, map, regenerated, report, small, stale, with_first_line};
use crate::r#gen::command::Mode;
use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::{Source, Tree};
use crate::system::{Invocation, Output, RunError, System};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

/// A machine that holds nothing and records each file it is asked to write.
#[derive(Default)]
struct Recording {
    /// The path of each file written, in order.
    paths: Mutex<Vec<PathBuf>>,
}

impl Recording {
    /// The path of each file it was asked to write, in order.
    fn written(&self) -> Vec<String> {
        self.paths.lock().map_or_else(
            |_| Vec::new(),
            |paths| {
                paths
                    .iter()
                    .map(|path| path.to_string_lossy().into_owned())
                    .collect()
            },
        )
    }
}

impl System for Recording {
    fn run(&self, _invocation: &Invocation) -> Result<Output, RunError> {
        Err(RunError::NotFound)
    }

    fn read(&self, _path: &Path) -> Result<String, String> {
        Err("No such file or directory".to_owned())
    }

    fn remove(&self, _path: &Path) -> Result<(), String> {
        Ok(())
    }

    fn write(&self, path: &Path, _text: &str) -> Result<(), String> {
        if let Ok(mut paths) = self.paths.lock() {
            paths.push(path.to_path_buf());
        }
        Ok(())
    }

    fn list(&self, _directory: &Path) -> Vec<PathBuf> {
        Vec::new()
    }

    // This machine holds no file: it reads none and lists none, so no path
    // of it is a link.
    fn is_link(&self, _path: &Path) -> bool {
        false
    }

    fn var(&self, _name: &str) -> Option<String> {
        None
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "`Instant` has no other constructor, and no test of the generator reads the time"
    )]
    fn now(&self) -> Instant {
        Instant::now()
    }
}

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

/// The generated first line takes the place of a hub's first line of text, and is put above a hub that opens with anything else.
///
/// Scenario: the line "The part." is written into a hub that opens with another sentence; into one that opens with its first section; into one that opens with a blank line; into one that opens with a heading underlined with `=`; into one that opens with a list; into an empty hub; and into a hub of one sentence with no line break.
///
/// Expected behavior:
/// - the sentence is replaced, and the rest stays;
/// - the section, the underlined heading and the list each stay whole, under the line and one blank line;
/// - the blank line stays, under the line;
/// - the empty hub holds the line, and the hub of one sentence holds the line and a line break.
#[test]
fn the_generated_first_line_replaces_a_line_of_text_and_is_put_above_anything_else() {
    let written = |text: &str| with_first_line(text, "The part.");

    assert_eq!(written("Old.\n\n## Rules\n"), "The part.\n\n## Rules\n");
    assert_eq!(
        written("## Rules\n\n- A rule.\n"),
        "The part.\n\n## Rules\n\n- A rule.\n"
    );
    assert_eq!(
        written("\n## Rules\n\n- A rule.\n"),
        "The part.\n\n## Rules\n\n- A rule.\n"
    );
    assert_eq!(
        written("A title\n=======\n\nText.\n"),
        "The part.\n\nA title\n=======\n\nText.\n"
    );
    assert_eq!(written("- an item\n"), "The part.\n\n- an item\n");
    assert_eq!(written(""), "The part.\n");
    assert_eq!(written("Old."), "The part.\n");
}

/// A hub written above what it held is current afterwards: the generator writes it once.
///
/// Scenario: the row's hub opens with its first section, and its part's own line is the map's.
///
/// Expected behavior:
/// - the hub is rewritten with the part's line above the section, which stays;
/// - the hub as rewritten is not rewritten again.
#[test]
fn a_hub_written_above_what_it_held_is_current_afterwards() {
    let mut tree = tree();
    tree.hubs.insert(
        "crates/faces".to_owned(),
        "## Rules\n\n- A rule.\n".to_owned(),
    );

    let first = regenerated(&tree, "crates/faces");

    assert_eq!(
        first.as_deref(),
        Some("What a caller meets.\n\n## Rules\n\n- A rule.\n")
    );
    tree.hubs
        .insert("crates/faces".to_owned(), first.unwrap_or_default());
    assert_eq!(regenerated(&tree, "crates/faces"), None);
}

/// The generator writes through no symbolic link: it stops at a stale hub that is one, and says so.
///
/// Scenario: a tree where the root's map and the row's first line are stale, and the row's hub is a symbolic link. The generator is asked to write, then to check. Then the root's hub and the hub of `formats` are links, and nothing is stale.
///
/// Expected behavior:
/// - asked to write, it writes the root's hub, which is a file, and then stops with an error that names the row's hub and says that nothing is written through a link: the row's hub is not written;
/// - asked to check, it names both hubs as stale, and its exit is `1`;
/// - a hub that is a link and current is nothing to write: the generator reports no line, and its exit is `0`.
#[test]
fn the_generator_writes_through_no_symbolic_link() {
    let mut linked = tree();
    linked.links.insert("crates/faces".to_owned());
    let machine = Recording::default();

    let wrote = report(&linked, &context(), &machine, Mode::Write);
    let checked = report(&linked, &context(), &Stub::default(), Mode::Check);

    assert_eq!(
        wrote,
        Err("the hub `crates/faces/AGENTS.md` is a symbolic link, and nothing is written through a link".to_owned())
    );
    assert_eq!(machine.written(), ["/r/AGENTS.md"]);
    assert_eq!(
        checked,
        Ok(Report {
            lines: vec![
                "stale AGENTS.md".to_owned(),
                "stale crates/faces/AGENTS.md".to_owned()
            ],
            exit: 1
        })
    );
    let mut current = tree();
    current.links.insert(String::new());
    current.links.insert("crates/formats".to_owned());
    current.hubs.insert(
        "crates/faces".to_owned(),
        "What a caller meets.\nThe row.\n".to_owned(),
    );
    current.hubs.insert(
        String::new(),
        "Root.\n\n## Map\n\n<!-- begin generated map -->\n- [`crates/`](crates/AGENTS.md): the Rust workspace: every crate.\n- [`tools/`](tools/AGENTS.md): the tools.\n<!-- end generated map -->\n".to_owned(),
    );
    assert_eq!(
        report(&current, &context(), &Stub::default(), Mode::Write),
        Ok(Report {
            lines: Vec::new(),
            exit: 0
        })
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

/// The generator writes no map where a folder holds no part, no hub that has no class, and no line taken from a hub that does not open with text.
///
/// Scenario: the hub of `formats`, whose folder holds no part, carries markers with a line written by hand between them. A hub with no class stands in `docs/spec`, and a line is given for its folder all the same. The hub of `tools` opens with an empty line; then with a heading.
///
/// Expected behavior:
/// - the hub of `formats` is not rewritten: its markers are a finding of `GUIDE-003`, and their lines stay;
/// - the hub with no class is not among the stale hubs, though its first line is not the line given;
/// - the root's map names `tools/` with its link and no line after it, for the empty line and for the heading alike.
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
    let unnamed = [
        "- [`crates/`](crates/AGENTS.md): the Rust workspace: every crate.",
        "- [`tools/`](tools/AGENTS.md)",
    ];
    assert_eq!(map(&tree, ""), unnamed);
    tree.hubs
        .insert("tools".to_owned(), "# The tools\n\nText.\n".to_owned());
    assert_eq!(map(&tree, ""), unnamed);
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
