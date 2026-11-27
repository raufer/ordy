// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-004`: no skill and no command file takes a name that a harness
//! keeps for itself.
//!
//! Claude Code keeps some names for commands and skills of its own, and
//! loads no skill and no command of a project under one of them. The guide
//! that takes such a name is then one that no session is given, and nothing
//! says so where it is written. The names are the ones that the harness's
//! own pages on skills and on its command `/ship` state: each of [`NAMES`],
//! and every name that opens with [`NAMESPACE`]. A name is compared without
//! regard to the case of its ASCII letters, as those pages say the harness
//! compares one.
//!
//! | Place | The name that it gives |
//! |---|---|
//! | a folder directly in `.agents/skills/` that holds anything | the folder's, which the front matter's `name` equals |
//! | a folder directly in `.claude/skills/` that holds anything | the folder's |
//! | a Markdown file under `.claude/commands/` | its path from that folder, less `.md`, with a `:` for each `/` |
//!
//! `.claude/skills` is where the harness looks for a project's skills, and
//! in this repository it is a link to `.agents/skills`. A folder that both
//! hold under one name is one skill, and is found once, at its place under
//! `.agents/skills/`.
//!
//! Not refused, since no page says that the harness refuses it: a name that
//! only opens with one of [`NAMES`], as `shipping` does; a command file
//! named `ship.md` in a folder below `.claude/commands/`, whose name is
//! then its folder's and its own; and `computer-use`, which those pages
//! give as the name of a server that the harness brings, and of no skill
//! and no command.

use crate::finding::Finding;
use crate::stages::guides::roster::{self, INDEX, SKILLS};
use crate::stages::guides::skills::form::LINT;
use crate::stages::guides::tree::Tree;

/// The names that the harness keeps, each whole.
pub const NAMES: [&str; 5] = [
    "anthropic-skills",
    "ship",
    "ship-local",
    "steward",
    "synced",
];

/// What every name of the namespace that the harness keeps opens with.
pub const NAMESPACE: &str = "anthropic-skills:";

/// The folder that the harness reads a project's skills from, from the top.
pub const HARNESS: &str = ".claude/skills";

/// The folder of the harness's command files, from the top.
pub const COMMANDS: &str = ".claude/commands";

/// What a command file's name ends with.
const MARKDOWN: &str = ".md";

/// What every fix says after its own instruction: the names to stay off.
const KEPT: &str = "The harness keeps `anthropic-skills`, `ship`, `ship-local`, `steward` and `synced`, and every name that opens with `anthropic-skills:`, in any case of letters";

/// Returns whether the harness keeps `name` for itself: one of [`NAMES`],
/// or a name that opens with [`NAMESPACE`], in any case of ASCII letters.
#[must_use]
pub fn reserved(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    NAMES.contains(&name.as_str()) || name.starts_with(NAMESPACE)
}

/// Returns the name of the command that the file at `path`, from the top,
/// gives: its path from [`COMMANDS`], less `.md`, with a `:` for each `/`.
/// `None` for a path that is no Markdown file under that folder.
#[must_use]
pub fn command(path: &str) -> Option<String> {
    let inside = path.strip_prefix(COMMANDS)?.strip_prefix('/')?;
    let named = inside.strip_suffix(MARKDOWN)?;
    (!named.is_empty() && !named.ends_with('/')).then(|| named.replace('/', ":"))
}

/// Returns whether a change to `path`, from the top, is a change to what
/// this file reads beyond the skills of `.agents/skills/`: the harness's
/// own folder of skills, anything under it, or anything under the folder of
/// its command files.
#[must_use]
pub fn watched(path: &str) -> bool {
    path == HARNESS
        || [HARNESS, COMMANDS].iter().any(|folder| {
            path.strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('/'))
        })
}

/// Returns the findings of each skill and each command file of the tree
/// whose name the harness keeps, in the order of their places.
#[must_use]
pub fn findings(tree: &Tree) -> Vec<Finding> {
    let own = roster::skills(tree);
    let linked: Vec<String> = roster::folders(tree, HARNESS)
        .into_iter()
        .filter(|skill| !own.contains(skill))
        .collect();
    let skills = own
        .iter()
        .map(|skill| (SKILLS, skill))
        .chain(linked.iter().map(|skill| (HARNESS, skill)))
        .filter(|(_, skill)| reserved(skill))
        .map(|(root, skill)| {
            Finding::new(
                LINT,
                &format!("{root}/{skill}/{INDEX}"),
                1,
                &format!("The skill's folder is named `{skill}`, a name that the harness keeps for itself, so the harness loads no skill of that name and no session is given this one"),
                &format!("Rename the folder, and the `name` of its front matter with it. {KEPT}"),
            )
        });
    let commands = tree.entries.iter().filter_map(|path| {
        let name = command(path).filter(|name| reserved(name))?;
        // A folder whose name ends like a command file's holds entries, and
        // gives no command itself.
        let folder = format!("{path}/");
        let holds = tree
            .entries
            .range(folder.clone()..)
            .next()
            .is_some_and(|next| next.starts_with(&folder));
        (!holds).then(|| {
            Finding::new(
                LINT,
                path,
                1,
                &format!("The command file gives the command `{name}`, a name that the harness keeps for itself, so the harness loads no command of that name"),
                &format!("Rename the file, or the folder of `{COMMANDS}/` that it lies in. {KEPT}"),
            )
        })
    });
    skills.chain(commands).collect()
}

#[cfg(test)]
mod tests;
