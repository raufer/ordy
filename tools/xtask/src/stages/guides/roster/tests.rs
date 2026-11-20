// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which file is which guide, by its place alone, and what the roster reads
//! of a tree.

use super::{Kind, kind, read, skill_of, skills, watched};
use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::Tree;

/// A tree whose walk met `entries`, files and folders.
fn walked(entries: &[&str]) -> Tree {
    Tree {
        entries: entries.iter().map(|path| (*path).to_owned()).collect(),
        ..Tree::default()
    }
}

/// A file is a guide by its place: an index, a reference, a pattern or a rule card.
///
/// Scenario: fifteen paths: a skill's index; a reference under `references/`, one directly in the skill's folder and one two folders down; an index's name deeper in a skill; a pattern; a rule card; and eight that are no guide: a Markdown file directly in the folder of the skills, a file of a skill that is no Markdown, a Markdown file in another folder of `.agents`, a rule card's name under another folder, a hub, and a Markdown file in a folder whose name only opens like the skills', the patterns' or the cards'.
///
/// Expected behavior:
/// - the first is an index, the next four are references, then a pattern and a rule card;
/// - the last eight are no guide of the roster.
#[test]
fn a_file_is_a_guide_by_its_place() {
    for (path, wanted) in [
        (".agents/skills/x/SKILL.md", Some(Kind::Index)),
        (".agents/skills/x/references/form.md", Some(Kind::Reference)),
        (".agents/skills/x/notes.md", Some(Kind::Reference)),
        (".agents/skills/x/a/b/deep.md", Some(Kind::Reference)),
        (".agents/skills/x/inner/SKILL.md", Some(Kind::Reference)),
        (".agents/patterns/one-value.md", Some(Kind::Pattern)),
        (".claude/rules/landing.md", Some(Kind::Card)),
        (".agents/skills/README.md", None),
        (".agents/skills/x/run.sh", None),
        (".agents/other/page.md", None),
        ("docs/.claude/rules/landing.md", None),
        ("tools/AGENTS.md", None),
        (".agents/skills-old/x/SKILL.md", None),
        (".agents/patterns-old/one-value.md", None),
        (".claude/rules-old/landing.md", None),
    ] {
        assert_eq!(kind(path), wanted, "{path}");
    }
}

/// A path belongs to the skill whose folder holds it, and a change under the three folders wakes the roster.
///
/// Scenario: a file of a skill, a file two folders down in one, a file directly in the folder of the skills, and a pattern; then seven changed paths: one under each of the three folders, whatever its kind of file, and four elsewhere, one of them a folder whose name only opens like the cards'.
///
/// Expected behavior:
/// - the two files of a skill belong to it, and the other two to none;
/// - the three paths under the folders are watched, and the four others are not.
#[test]
fn a_path_belongs_to_its_skill_and_a_change_under_the_three_folders_is_watched() {
    assert_eq!(skill_of(".agents/skills/x/SKILL.md"), Some("x"));
    assert_eq!(skill_of(".agents/skills/x/references/a.md"), Some("x"));
    assert_eq!(skill_of(".agents/skills/README.md"), None);
    assert_eq!(skill_of(".agents/patterns/a.md"), None);
    for path in [
        ".agents/skills/x/run.sh",
        ".agents/patterns/a.md",
        ".claude/rules/landing.md",
    ] {
        assert!(watched(path), "{path}");
    }
    for path in [
        ".claude/settings.json",
        ".claude/rules-old/landing.md",
        ".agents/README.md",
        "docs/spec/output.md",
    ] {
        assert!(!watched(path), "{path}");
    }
}

/// The roster reads every guide that is no hub, in the order of their paths, and names each skill once.
///
/// Scenario: a tree with two skills, one with an index and a reference and one with a script alone; a pattern; a rule card; a folder of a skill whose name ends like a Markdown file's, with a file in it; and a hub.
///
/// Expected behavior:
/// - the roster holds the five guides, each with its kind and its text, in the order of their paths, and neither the hub nor the folder;
/// - the two skills are named once each, the one without an index too.
#[test]
fn the_roster_reads_every_guide_that_is_no_hub_and_names_each_skill_once() {
    let stub = Stub {
        files: vec![
            ("AGENTS.md", "The root.\n"),
            (".agents/skills/a/SKILL.md", "index\n"),
            (".agents/skills/a/references/one.md", "reference\n"),
            (".agents/skills/a/folder.md/inner.md", "inner\n"),
            (".agents/skills/b/run.sh", "echo\n"),
            (".agents/patterns/p.md", "pattern\n"),
            (".claude/rules/c.md", "card\n"),
        ],
        ..Stub::default()
    };
    let tree = walked(&[
        "AGENTS.md",
        ".agents",
        ".agents/skills",
        ".agents/skills/a",
        ".agents/skills/a/SKILL.md",
        ".agents/skills/a/references",
        ".agents/skills/a/references/one.md",
        ".agents/skills/a/folder.md",
        ".agents/skills/a/folder.md/inner.md",
        ".agents/skills/b",
        ".agents/skills/b/run.sh",
        ".agents/patterns",
        ".agents/patterns/p.md",
        ".claude",
        ".claude/rules",
        ".claude/rules/c.md",
    ]);

    let guides = read(&tree, &context(), &stub).unwrap_or_else(|failed| panic!("{failed:?}"));

    let seen: Vec<(&str, Kind, &str)> = guides
        .iter()
        .map(|guide| (guide.path.as_str(), guide.kind, guide.text.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            (".agents/patterns/p.md", Kind::Pattern, "pattern\n"),
            (".agents/skills/a/SKILL.md", Kind::Index, "index\n"),
            (
                ".agents/skills/a/folder.md/inner.md",
                Kind::Reference,
                "inner\n"
            ),
            (
                ".agents/skills/a/references/one.md",
                Kind::Reference,
                "reference\n"
            ),
            (".claude/rules/c.md", Kind::Card, "card\n"),
        ]
    );
    assert_eq!(skills(&tree), ["a", "b"]);
}

/// A guide that cannot be read is this tool's failure, which names the file.
///
/// Scenario: a tree whose one rule card is listed and cannot be read.
///
/// Expected behavior:
/// - the roster is a failure of `xtask`, whose message names the card and the system's reason.
#[test]
fn a_guide_that_cannot_be_read_is_the_tool_s_failure() {
    let stub = Stub {
        files: vec![(".claude/rules/c.md", "card\n")],
        unreadable: vec![".claude/rules/c.md"],
        ..Stub::default()
    };
    let tree = walked(&[".claude", ".claude/rules", ".claude/rules/c.md"]);

    let failed = read(&tree, &context(), &stub).expect_err("the card cannot be read");

    assert_eq!(failed.tool, "xtask");
    assert_eq!(
        failed.message,
        "The file `.claude/rules/c.md` cannot be read: Permission denied."
    );
}
