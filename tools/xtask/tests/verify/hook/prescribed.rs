// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commands that the skill `shipping` prescribes, each given to the
//! guard as the skill writes it and as the arguments of a script.

use std::collections::BTreeSet;

use xtask::hook::shell::judge;

/// The skill, as the repository holds it.
const SKILL: &str = include_str!("../../../../../.agents/skills/shipping/SKILL.md");

/// The section whose code spans name what a session never runs.
const NEVER: &str = "## What a session never does";

/// The programs whose commands the skill names.
const PROGRAMS: [&str; 3] = ["git", "gh", "cargo"];

/// The lines of the skill's code blocks of a shell, and the commands that
/// its prose names: each line between a fence with `sh` and the next
/// fence; and each code span outside a code block and outside the section
/// [`NEVER`] whose first word is one of [`PROGRAMS`].
fn prescribed() -> (Vec<&'static str>, BTreeSet<&'static str>) {
    let (mut blocks, mut named) = (Vec::new(), BTreeSet::new());
    let (mut fenced, mut shell, mut never) = (false, false, false);
    for line in SKILL.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            shell = !fenced && trimmed == "```sh";
            fenced = !fenced;
        } else if fenced {
            if shell {
                blocks.push(trimmed);
            }
        } else {
            if line.starts_with("## ") {
                never = line == NEVER;
            }
            let spans = line.split('`').skip(1).step_by(2);
            let commands = spans.filter(|span| {
                let program = span.split(' ').next().unwrap_or_default();
                !never && PROGRAMS.contains(&program)
            });
            named.extend(commands);
        }
    }
    (blocks, named)
}

/// `command` with a word in place of each thing that the skill leaves
/// open: small letters between `<` and `>`.
fn filled(command: &str) -> String {
    let mut filled = String::new();
    let mut rest = command;
    while let Some((before, after)) = rest.split_once('<') {
        filled.push_str(before);
        match after.split_once('>') {
            Some((name, tail))
                if !name.is_empty() && name.chars().all(|letter| letter.is_ascii_lowercase()) =>
            {
                filled.push('x');
                rest = tail;
            }
            Some(_) | None => {
                filled.push('<');
                rest = after;
            }
        }
    }
    filled.push_str(rest);
    filled
}

/// Every command that the skill `shipping` prescribes goes ahead, as the
/// skill writes it and as the arguments of a script.
///
/// Scenario: the lines of the skill's code blocks of a shell, and the
/// commands that its prose names in a code span outside the section of
/// what a session never does, each read from the skill's own text, with a
/// word in place of what the skill leaves open; each is given to the guard
/// as written, after `sh act.sh`, after `./act.sh` and after a script that
/// takes two words of its own, with the branch `topic` checked out.
///
/// Expected behavior:
/// - the skill's blocks hold seven lines, the first of them the question
///   of who the session is and the last `cargo xtask land` with a pull
///   request;
/// - its prose names 24 commands, `git fetch origin`, `gh pr view` and
///   `cargo xtask land --check <n>` among them, and neither `gh pr merge`
///   nor a push to `main`, which its section of what a session never does
///   names;
/// - a word stands in place of each thing left open: `gh pr checks x`;
/// - each command goes ahead in each of the four forms.
#[test]
fn every_command_that_the_skill_shipping_prescribes_goes_ahead_plain_and_behind_a_script() {
    let (blocks, named) = prescribed();
    assert_eq!(blocks.len(), 7);
    assert_eq!(
        (blocks.first(), blocks.last()),
        (
            Some(
                &"gh api graphql -f query='query { viewer { login databaseId } }'  # who this session's `gh` is"
            ),
            Some(&"cargo xtask land <n>  # judges, and squashes what nothing holds")
        )
    );
    assert_eq!(named.len(), 24);
    for command in [
        "git fetch origin",
        "gh pr view",
        "cargo xtask land --check <n>",
    ] {
        assert!(named.contains(command), "{command}");
    }
    assert!(SKILL.contains("`gh pr merge`") && !named.contains("gh pr merge"));
    assert_eq!(
        filled("gh pr checks <n> 2>&1 | head -n <lines> <<EOF"),
        "gh pr checks x 2>&1 | head -n x <<EOF"
    );

    for command in blocks.into_iter().chain(named) {
        let command = filled(command);
        for line in [
            command.clone(),
            format!("sh act.sh {command}"),
            format!("./act.sh {command}"),
            format!("sh act.sh --as helper {command}"),
        ] {
            assert_eq!(judge(&line, Some("topic")), None, "{line}");
        }
    }
}
