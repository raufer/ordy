// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-004`: no skill and no command file takes a name that a harness
//! keeps for itself.
//!
//! Claude Code keeps some names for commands and skills of its own. While
//! it keeps them, it loads no skill and no command of a project under one
//! of them, and nothing says so where the guide is written. It lets go of
//! `ship`, `ship-local` and `steward` only in a session where the variable
//! of `.claude/settings.json` applies, and a guide of the tree must load
//! in every session: under a harness that does not know the variable, in a
//! session started in a folder below the top, and wherever else the
//! variable does not apply. So a guide takes none of the names, with the
//! variable or without it. The names are the ones that the harness's
//! own pages on skills and on its command `/ship` state: each of [`KEPT`]
//! and every name that opens with [`NAMESPACE`], for a skill and for a
//! command; and [`SYNCED`], for a skill's folder alone. A name is compared
//! without regard to the case of its ASCII letters, as those pages say the
//! harness compares one.
//!
//! | Place | The name that it gives |
//! |---|---|
//! | a folder directly in `.agents/skills/` that holds anything | the folder's, which the front matter's `name` equals |
//! | a folder directly in a `.claude/skills/`, in any folder of the tree, that holds anything | the folder's, and the `name` of its index's front matter |
//! | a Markdown file under a `.claude/commands/`, in any folder of the tree | its path from that folder, less `.md`, with a `:` for each `/` |
//!
//! `.claude/skills` is where the harness looks for a project's skills, at
//! the top and in the folders below it. At the top of this repository it
//! is a link to `.agents/skills`. A `.claude/skills` that is a link is not
//! read through: what it leads to is judged where it stands. One that is a
//! folder of its own is read whole, and so is the name that an index there
//! states, since no other lint holds that name to its folder's.
//!
//! Not refused, since no page says that the harness refuses it: a name that
//! only opens with one of [`KEPT`], as `shipping` does; a command file
//! under a folder named for a command of the harness, as `ship/review.md`,
//! whose name is then `ship:review`, and is not judged; a command file
//! named `synced.md`; and `computer-use`, which those pages give as the
//! name of a server that the harness brings, and of no skill and no
//! command.

use std::collections::BTreeSet;

use crate::context::Context;
use crate::finding::Finding;
use crate::stages::guides::roster::{self, Guide, INDEX, Kind, MARKDOWN, SKILLS};
use crate::stages::guides::skills::form::LINT;
use crate::stages::guides::skills::front::{self, NAME};
use crate::stages::guides::tree::Tree;
use crate::system::System;

/// The names that the harness keeps, for a skill and for a command, each
/// whole.
pub const KEPT: [&str; 4] = ["anthropic-skills", "ship", "ship-local", "steward"];

/// The name that the harness keeps for a skill's folder alone.
pub const SYNCED: &str = "synced";

/// What every name of the namespace that the harness keeps opens with.
pub const NAMESPACE: &str = "anthropic-skills:";

/// The folder that the harness reads a project's skills from, in the
/// folder that it stands in.
pub const HARNESS: &str = ".claude/skills";

/// The folder of the harness's command files, in the folder that it stands
/// in.
pub const COMMANDS: &str = ".claude/commands";

/// What the fix of a skill's folder says to do.
const RENAME: &str = "Rename the folder, and the `name` of its front matter with it";

/// What every fix says after its own instruction: the names to stay off.
const NAMES: &str = "The harness keeps `anthropic-skills`, `ship`, `ship-local` and `steward`, every name that opens with `anthropic-skills:`, and `synced` for a skill's folder, in any case of letters";

/// Returns whether the harness keeps `name` for itself, as a skill's name
/// or a command's: one of [`KEPT`], or a name that opens with
/// [`NAMESPACE`], in any case of ASCII letters.
#[must_use]
pub fn reserved(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    KEPT.contains(&name.as_str()) || name.starts_with(NAMESPACE)
}

/// Returns whether the harness keeps `name` as the name of a skill's
/// folder: a name that [`reserved`] holds, or [`SYNCED`], in any case of
/// ASCII letters.
#[must_use]
pub fn reserved_folder(name: &str) -> bool {
    reserved(name) || name.eq_ignore_ascii_case(SYNCED)
}

/// Returns where `folder` stands in `path`, from the top, and what follows
/// it there, for the first folder of the tree on the way to `path` that
/// holds `folder`: the top, or any folder below it.
#[must_use]
pub fn below<'path>(path: &'path str, folder: &str) -> Option<(&'path str, &'path str)> {
    let mut starts = std::iter::once(0).chain(path.match_indices('/').map(|(at, _)| at + 1));
    starts.find_map(|at| {
        let rest = roster::inside(path.get(at..)?, folder)?;
        Some((path.get(..at + folder.len())?, rest))
    })
}

/// Returns the name of the command that the file at `path`, from the top,
/// gives: its path from the [`COMMANDS`] that holds it, less `.md`, with a
/// `:` for each `/`. `None` for a path that is no Markdown file under such
/// a folder.
#[must_use]
pub fn command(path: &str) -> Option<String> {
    let (_, inside) = below(path, COMMANDS)?;
    let named = inside.strip_suffix(MARKDOWN)?;
    (!named.is_empty() && !named.ends_with('/')).then(|| named.replace('/', ":"))
}

/// Returns whether a change to `path`, from the top, is a change to what
/// this file reads beyond the skills of `.agents/skills/`: a
/// [`HARNESS`] itself, in any folder, anything under one, or anything
/// under a [`COMMANDS`].
#[must_use]
pub fn watched(path: &str) -> bool {
    path == HARNESS
        || path.ends_with(&format!("/{HARNESS}"))
        || [HARNESS, COMMANDS]
            .iter()
            .any(|folder| below(path, folder).is_some())
}

/// The finding of a skill at `index` that takes the kept name `name`, said
/// as `what` gives it.
fn skill(index: &str, what: &str, name: &str, fix: &str) -> Finding {
    Finding::new(
        LINT,
        index,
        1,
        &format!(
            "The skill's {what} `{name}`, a name that the harness keeps for itself, so the harness loads no skill of that name and no session is given this one"
        ),
        &format!("{fix}. {NAMES}"),
    )
}

/// The name that the index at `path` states in its front matter, when it
/// can be read and states one as a text.
fn stated(path: &str, context: &Context, system: &dyn System) -> Option<String> {
    let text = system.read(&context.root.join(path)).ok()?;
    let index = Guide {
        path: path.to_owned(),
        kind: Kind::Index,
        text,
    };
    front::read(&index).text(NAME).map(str::to_owned)
}

/// Returns the findings of each skill and each command file of the tree
/// whose name the harness keeps, in the order of their places.
#[must_use]
pub fn findings(tree: &Tree, context: &Context, system: &dyn System) -> Vec<Finding> {
    let mut found: Vec<Finding> = roster::skills(tree)
        .iter()
        .filter(|folder| reserved_folder(folder))
        .map(|folder| {
            skill(
                &format!("{SKILLS}/{folder}/{INDEX}"),
                "folder is named",
                folder,
                RENAME,
            )
        })
        .collect();
    let places: BTreeSet<&str> = tree
        .entries
        .iter()
        .filter_map(|path| below(path, HARNESS).map(|(place, _)| place))
        .filter(|place| !system.is_link(&context.root.join(place)))
        .collect();
    for place in places {
        for folder in roster::folders(tree, place) {
            let index = format!("{place}/{folder}/{INDEX}");
            if reserved_folder(&folder) {
                found.push(skill(&index, "folder is named", &folder, RENAME));
            } else if let Some(name) = tree
                .entries
                .contains(&index)
                .then(|| stated(&index, context, system))
                .flatten()
                .filter(|name| reserved(name))
            {
                found.push(skill(
                    &index,
                    "front matter names it",
                    &name,
                    "Give the skill another `name`",
                ));
            }
        }
    }
    found.extend(tree.entries.iter().filter_map(|path| {
        let name = command(path).filter(|name| reserved(name))?;
        // A folder whose name ends like a command file's gives no command.
        (!roster::holds(tree, path)).then(|| {
            Finding::new(
                LINT,
                path,
                1,
                &format!("The command file gives the command `{name}`, a name that the harness keeps for itself, so the harness loads no command of that name"),
                &format!("Rename the file, or the folder that it lies in. {NAMES}"),
            )
        })
    }));
    found
}

#[cfg(test)]
mod tests;
