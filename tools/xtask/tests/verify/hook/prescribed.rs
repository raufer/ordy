// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commands that the skill `shipping` prescribes, each given to the
//! guard as the skill writes it and as the arguments of a script.

use xtask::hook::shell::judge;

/// The skill, as the repository holds it.
const SKILL: &str = include_str!("../../../../../.agents/skills/shipping/SKILL.md");

/// The commands that the skill names in its prose, each in a code span.
const NAMED: [&str; 18] = [
    "git branch --show-current",
    "git switch -c <name>",
    "gh auth status",
    "cargo xtask verify",
    "git log -1 --format=%B",
    "git fetch origin",
    "git merge origin/main",
    "cargo xtask gen",
    "gh pr view",
    "gh pr edit <n> --body-file <file>",
    "gh run list --commit <head>",
    "gh run view <run> --log-failed",
    "gh run rerun <run> --failed",
    "git worktree add --detach <folder> origin/main",
    "git worktree remove <folder>",
    "git log -1 origin/main",
    "git switch --detach origin/main",
    "cargo xtask land --check <n>",
];

/// The lines of the skill's code blocks of a shell: each line between a
/// line that is a fence with `sh` and the next line that is a fence.
fn blocks() -> Vec<&'static str> {
    let mut lines = Vec::new();
    let mut inside = false;
    for line in SKILL.lines().map(str::trim) {
        if line == "```sh" {
            inside = true;
        } else if line == "```" {
            inside = false;
        } else if inside {
            lines.push(line);
        }
    }
    lines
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
/// Scenario: the lines of the skill's code blocks of a shell, and eighteen
/// commands that its prose names in a code span, each with a word in place
/// of what the skill leaves open; each is given to the guard as written,
/// after `sh act.sh` and after `./act.sh`, with the branch `topic` checked
/// out.
///
/// Expected behavior:
/// - the skill's blocks hold seven lines, the first of them the question
///   of who the session is and the last `cargo xtask land` with a pull
///   request;
/// - the skill's prose holds each of the eighteen, in a code span;
/// - a word stands in place of each thing left open: `gh pr checks x`;
/// - each command goes ahead in each of the three forms.
#[test]
fn every_command_that_the_skill_shipping_prescribes_goes_ahead_plain_and_behind_a_script() {
    let blocks = blocks();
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
    for command in NAMED {
        assert!(SKILL.contains(&format!("`{command}`")), "{command}");
    }
    assert_eq!(
        filled("gh pr checks <n> 2>&1 | head -n <lines> <<EOF"),
        "gh pr checks x 2>&1 | head -n x <<EOF"
    );

    for command in blocks.into_iter().chain(NAMED) {
        let command = filled(command);
        for line in [
            command.clone(),
            format!("sh act.sh {command}"),
            format!("./act.sh {command}"),
        ] {
            assert_eq!(judge(&line, Some("topic")), None, "{line}");
        }
    }
}
