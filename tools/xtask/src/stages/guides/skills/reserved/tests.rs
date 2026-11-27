// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `GUIDE-004` holds of a skill's and a command file's name: none that
//! a harness keeps for itself.

use super::{NAMES, command, findings, reserved, watched};
use crate::stages::guides::tree::Tree;

/// What every fix says of the names that the harness keeps.
const KEPT: &str = "The harness keeps `anthropic-skills`, `ship`, `ship-local`, `steward` and `synced`, and every name that opens with `anthropic-skills:`, in any case of letters.";

/// The lines that the lint prints for a tree that holds `paths`.
fn printed(paths: &[&str]) -> Vec<String> {
    let tree = Tree {
        entries: paths.iter().map(|path| (*path).to_owned()).collect(),
        ..Tree::default()
    };
    findings(&tree).iter().map(ToString::to_string).collect()
}

/// The finding of the skill in `folder`, from the top, named `name`.
fn skill(folder: &str, name: &str) -> String {
    format!(
        "[GUIDE-004] {folder}/{name}/SKILL.md:1: The skill's folder is named `{name}`, a name that the harness keeps for itself, so the harness loads no skill of that name and no session is given this one. — fix: Rename the folder, and the `name` of its front matter with it. {KEPT}"
    )
}

/// The finding of the command file at `path`, which gives the command `name`.
fn file(path: &str, name: &str) -> String {
    format!(
        "[GUIDE-004] {path}:1: The command file gives the command `{name}`, a name that the harness keeps for itself, so the harness loads no command of that name. — fix: Rename the file, or the folder of `.claude/commands/` that it lies in. {KEPT}"
    )
}

/// Each name that the harness keeps is reserved in any case of letters, and so is each name of its namespace.
///
/// Scenario: the five names written out, each in small letters, in capitals and with one capital; the namespace's opening alone, a name in it, and that name in capitals.
///
/// Expected behavior:
/// - the list holds the five names written here, in their order;
/// - each of the five is reserved in each of its three spellings;
/// - the opening `anthropic-skills:` is reserved alone, with a name after it, and in capitals.
#[test]
fn each_name_that_the_harness_keeps_is_reserved_in_any_case_of_letters() {
    assert_eq!(
        NAMES,
        [
            "anthropic-skills",
            "ship",
            "ship-local",
            "steward",
            "synced"
        ]
    );
    for name in [
        "anthropic-skills",
        "ANTHROPIC-SKILLS",
        "Anthropic-skills",
        "ship",
        "SHIP",
        "Ship",
        "ship-local",
        "SHIP-LOCAL",
        "Ship-local",
        "steward",
        "STEWARD",
        "Steward",
        "synced",
        "SYNCED",
        "Synced",
    ] {
        assert!(reserved(name), "{name}");
    }
    for name in [
        "anthropic-skills:",
        "anthropic-skills:pdf",
        "ANTHROPIC-SKILLS:PDF",
    ] {
        assert!(reserved(name), "{name}");
    }
}

/// A name that only opens or ends with a kept one, or holds it after a folder's name, is not reserved.
///
/// Scenario: names that open with a kept name and go on, one a letter short of a kept name, a kept name after a `:` and before one, the namespace's opening without its `:` and with another mark in its place, the name of the harness's server for a desktop, and no name at all.
///
/// Expected behavior:
/// - none is reserved.
#[test]
fn a_name_that_only_opens_or_ends_with_a_kept_one_is_not_reserved() {
    for name in [
        "shipping",
        "ship-it",
        "ship-locally",
        "stewards",
        "synced-notes",
        "shi",
        "team:ship",
        "ship:team",
        "anthropic-skills-notes",
        "anthropic-skills.pdf",
        "anthropic-skill",
        "team:anthropic-skills:pdf",
        "computer-use",
        "",
    ] {
        assert!(!reserved(name), "{name}");
    }
}

/// A command file is named by its path below the folder of command files, with a `:` for each folder.
///
/// Scenario: a Markdown file directly in `.claude/commands/`, one a folder below, and one two folders below; then a file there that is no Markdown, the folder itself, a file whose name is `.md` alone, a Markdown file of a folder whose name only opens like it, and a rule card.
///
/// Expected behavior:
/// - the three files give `deploy`, `frontend:component` and `a:b:c`;
/// - each of the five others gives no command.
#[test]
fn a_command_file_is_named_by_its_path_with_a_colon_for_each_folder() {
    assert_eq!(
        command(".claude/commands/deploy.md").as_deref(),
        Some("deploy")
    );
    assert_eq!(
        command(".claude/commands/frontend/component.md").as_deref(),
        Some("frontend:component")
    );
    assert_eq!(
        command(".claude/commands/a/b/c.md").as_deref(),
        Some("a:b:c")
    );
    for path in [
        ".claude/commands/deploy.txt",
        ".claude/commands",
        ".claude/commands/.md",
        ".claude/commands-old/deploy.md",
        ".claude/rules/ship.md",
    ] {
        assert_eq!(command(path), None, "{path}");
    }
}

/// A skill whose folder takes a kept name is a finding at its index, and a skill beside it is none.
///
/// Scenario: the skills `ship`, `shipping` and `anthropic-skills:pdf`, each a folder of `.agents/skills/` with its index, and a rule card named `ship.md`.
///
/// Expected behavior:
/// - two findings, in the order of their places: `anthropic-skills:pdf` and `ship`, each at the first line of its index, with the names that the harness keeps in its fix;
/// - `shipping` and the rule card give none.
#[test]
fn a_skill_whose_folder_takes_a_kept_name_is_a_finding_at_its_index() {
    assert_eq!(
        printed(&[
            ".agents/skills/anthropic-skills:pdf/SKILL.md",
            ".agents/skills/ship/SKILL.md",
            ".agents/skills/shipping/SKILL.md",
            ".claude/rules/ship.md",
        ]),
        [
            skill(".agents/skills", "anthropic-skills:pdf"),
            skill(".agents/skills", "ship"),
        ]
    );
}

/// A skill of the harness's own folder is found there, and one that both folders hold is found once.
///
/// Scenario: `.claude/skills/` holds `Synced`, which `.agents/skills/` does not hold, and `steward` and `guides`, which it holds too, as a link between the two folders shows them.
///
/// Expected behavior:
/// - two findings: `steward` at its index under `.agents/skills/`, and `Synced`, as its folder spells it, at its index under `.claude/skills/`;
/// - `steward` gives none under `.claude/skills/`, and `guides` none at all.
#[test]
fn a_skill_of_the_harness_s_folder_is_found_there_and_one_that_both_hold_once() {
    assert_eq!(
        printed(&[
            ".agents/skills/guides/SKILL.md",
            ".agents/skills/steward/SKILL.md",
            ".claude/skills/Synced/SKILL.md",
            ".claude/skills/guides/SKILL.md",
            ".claude/skills/steward/SKILL.md",
        ]),
        [
            skill(".agents/skills", "steward"),
            skill(".claude/skills", "Synced"),
        ]
    );
}

/// A command file whose command takes a kept name is a finding at the file, and one that a folder names apart is none.
///
/// Scenario: under `.claude/commands/`: `ship.md`; `anthropic-skills.md`; a file `pdf.md` in a folder `anthropic-skills`; a file `ship.md` in a folder `team`; a file `pdf.md` in a folder `anthropic-skills` below `team`; `notes.md`; and a folder named `steward.md` that holds a file.
///
/// Expected behavior:
/// - three findings, in the order of their places: `anthropic-skills.md`, the file in the folder `anthropic-skills`, whose command is `anthropic-skills:pdf`, and `ship.md`;
/// - the two files below `team`, `notes.md` and the folder named like a command file give none.
#[test]
fn a_command_file_whose_command_takes_a_kept_name_is_a_finding_at_the_file() {
    assert_eq!(
        printed(&[
            ".claude/commands",
            ".claude/commands/anthropic-skills",
            ".claude/commands/anthropic-skills.md",
            ".claude/commands/anthropic-skills/pdf.md",
            ".claude/commands/notes.md",
            ".claude/commands/ship.md",
            ".claude/commands/steward.md",
            ".claude/commands/steward.md/notes.txt",
            ".claude/commands/team",
            ".claude/commands/team/anthropic-skills/pdf.md",
            ".claude/commands/team/ship.md",
        ]),
        [
            file(".claude/commands/anthropic-skills.md", "anthropic-skills"),
            file(
                ".claude/commands/anthropic-skills/pdf.md",
                "anthropic-skills:pdf"
            ),
            file(".claude/commands/ship.md", "ship"),
        ]
    );
}

/// A change to the harness's folder of skills or to a command file wakes what reads them, and a neighbour does not.
///
/// Scenario: the link `.claude/skills` itself, a file under it, a command file and one a folder below are each a changed path; then the harness's table of hooks, the folder of command files as a path of its own, and a file of a folder whose name only opens like the harness's folder of skills.
///
/// Expected behavior:
/// - each of the first four is watched;
/// - none of the three others is.
#[test]
fn a_change_to_the_harness_s_skills_or_commands_is_watched() {
    for path in [
        ".claude/skills",
        ".claude/skills/guides/SKILL.md",
        ".claude/commands/deploy.md",
        ".claude/commands/team/deploy.md",
    ] {
        assert!(watched(path), "{path}");
    }
    for path in [
        ".claude/settings.json",
        ".claude/commands",
        ".claude/skills-old/guides/SKILL.md",
    ] {
        assert!(!watched(path), "{path}");
    }
}
