// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-004`: a skill's index opens with its front matter, in its form;
//! an index, a reference, a pattern and a rule card are inside their sizes
//! and hold no raw HTML; and every reference is linked from its index.
//!
//! The front matter stands between two `---` lines, and holds two keys and
//! no other: `name`, a text equal to the name of the skill's folder, and
//! `description`, a text of at most 500 characters that holds the words
//! `Use when`, the cue by which a harness decides to open the skill. A
//! folder of `.agents/skills/` that holds anything is a skill, and has an
//! index. Raw HTML, a block of it or a tag inside a line, a comment too, is
//! refused in each of these guides as `GUIDE-003` refuses it in a hub: the
//! lints on a guide's prose and on its commands read what its Markdown
//! says, and so does an agent.
//!
//! | Guide | Lines | Tokens |
//! |---|---|---|
//! | an index | 300 | 5,000 |
//! | a reference, and a pattern, which is held as one | 500 | 8,000 |
//! | a rule card | 30 | none of its own: the cards together are `GUIDE-002`'s |
//!
//! A token is four characters, rounded up. A reference is linked from its
//! index when a link that the index renders leads to it, read as
//! `GUIDE-001` reads a link. That a reference which an index links exists
//! is `GUIDE-001`'s, which judges every link of the index.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::finding::Finding;
use crate::stages::guides::allowance::{thousands, tokens};
use crate::stages::guides::claims::led;
use crate::stages::guides::markdown;
use crate::stages::guides::roster::{self, Guide, INDEX, Kind, SKILLS};
use crate::stages::guides::skills::front::{self, DESCRIPTION, Front, NAME, counted};
use crate::stages::guides::tree::Tree;

/// The lint's id.
pub const LINT: &str = "GUIDE-004";

/// The most characters that a description holds.
pub const DESCRIPTION_CHARACTERS: usize = 500;

/// The words that a description holds, which say when to open the skill.
pub const CUE: &str = "Use when";

/// How a front matter is written, as a fix says it.
const FORM: &str = "Open the index with a `---` line, `name: <the folder's name>`, `description: \"<what the skill covers>. Use when <what the reader is about to do>.\"` and a `---` line";

/// Returns the most lines and the most tokens that a guide of `kind`
/// holds, with the guide's name as a finding says it; `None` for a hub,
/// whose class gives its own.
#[must_use]
pub const fn sizes(kind: Kind) -> Option<(usize, Option<usize>, &'static str)> {
    match kind {
        Kind::Hub | Kind::TopFile => None,
        Kind::Index => Some((300, Some(5_000), "a skill's index")),
        Kind::Reference => Some((500, Some(8_000), "a reference")),
        Kind::Pattern => Some((500, Some(8_000), "a pattern")),
        Kind::Card => Some((30, None, "a rule card")),
    }
}

/// Returns `GUIDE-004`'s findings over the guides of the tree that are no
/// hub.
#[must_use]
pub fn findings(tree: &Tree, guides: &[Guide]) -> Vec<Finding> {
    let mut found = Vec::new();
    for skill in roster::skills(tree) {
        let path = format!("{SKILLS}/{skill}/{INDEX}");
        let Some(index) = guides.iter().find(|guide| guide.path == path) else {
            found.push(Finding::new(
                LINT,
                &path,
                1,
                &format!("The skill `{skill}` has no index: its folder holds no `{INDEX}`, which is the file that a harness lists a skill by"),
                &format!("Write `{path}`, or remove the folder. {FORM}"),
            ));
            continue;
        };
        found.extend(front_matter(index, &skill));
        let linked: BTreeSet<String> = markdown::read_with(&index.text, index.options())
            .links
            .iter()
            .filter_map(|(_, target)| led(index.folder(), target))
            .collect();
        for reference in guides
            .iter()
            .filter(|guide| guide.kind == Kind::Reference && guide.skill() == Some(skill.as_str()))
        {
            if !linked.contains(&reference.path) {
                found.push(Finding::new(
                    LINT,
                    &reference.path,
                    1,
                    &format!("No link of the skill's index, `{path}`, leads to this reference, so a reader of the skill never learns of it"),
                    "Link it from the index, where the index says when to open it, or remove the file",
                ));
            }
        }
    }
    for guide in guides {
        found.extend(size(guide));
        found.extend(raw_html(guide));
    }
    found
}

/// The findings of the raw HTML of a guide that is no hub: one for each
/// block of it, and one for each line that holds a tag. The markers of a
/// hub's generated map are raw HTML in any other guide.
fn raw_html(guide: &Guide) -> Vec<Finding> {
    let page = markdown::read_with(&guide.text, guide.options());
    let lines: BTreeSet<u32> = page
        .html
        .iter()
        .chain(&page.begins)
        .chain(&page.ends)
        .copied()
        .collect();
    lines
        .into_iter()
        .map(|line| {
            Finding::new(
                LINT,
                &guide.path,
                line,
                "The guide holds raw HTML, and a guide is Markdown, so that an agent and the lints read every line of it as it is written",
                "Write the line as Markdown, or remove it; a code name that holds angle brackets, such as `Option<String>`, is written in a code span",
            )
        })
        .collect()
}

/// The findings of an index's front matter, for the skill in the folder
/// named `skill`.
fn front_matter(index: &Guide, skill: &str) -> Vec<Finding> {
    let at = |message: &str, fix: &str| Finding::new(LINT, &index.path, 1, message, fix);
    let keys = match front::read(index) {
        Front::Missing => {
            return vec![at(
                "The index does not open with its front matter: its first line is no `---` that a later `---` line closes",
                FORM,
            )];
        }
        Front::Unread => {
            return vec![at(
                "The front matter does not read as YAML that maps keys to values",
                FORM,
            )];
        }
        Front::Read(keys) => keys,
    };
    let mut found = Vec::new();
    match keys.get(NAME) {
        None => found.push(at("The front matter holds no `name`", FORM)),
        Some(Value::String(name)) if name != skill => found.push(at(
            &format!("The front matter names the skill `{name}`, and its folder is `{skill}`"),
            &format!("Write `name: {skill}`, or rename the folder"),
        )),
        Some(Value::String(_)) => {}
        // What YAML reads as a number, a truth value or nothing is a text
        // once it stands in quotes.
        Some(Value::Number(_) | Value::Bool(_) | Value::Null) => found.push(at(
            "The front matter's `name` is no text",
            &format!("Write the name in quotes, `name: \"{skill}\"`, so that YAML reads a text"),
        )),
        Some(Value::Array(_) | Value::Object(_)) => {
            found.push(at("The front matter's `name` is no text", FORM));
        }
    }
    match keys
        .get(DESCRIPTION)
        .map(|description| description.as_str())
    {
        None => found.push(at("The front matter holds no `description`", FORM)),
        Some(None) => found.push(at("The front matter's `description` is no text", FORM)),
        Some(Some(description)) => {
            let held = counted(description).chars().count();
            if held > DESCRIPTION_CHARACTERS {
                found.push(at(
                    &format!("The description holds {held} characters, and a skill's description holds {DESCRIPTION_CHARACTERS} at most"),
                    "Shorten it to what the skill covers and when to open it: the index says the rest",
                ));
            }
            if !description.contains(CUE) {
                found.push(at(
                    &format!("The description holds no `{CUE}`, the cue that says when to open the skill"),
                    &format!("End the description with a sentence that opens `{CUE}` and says what the reader is about to do"),
                ));
            }
        }
    }
    for key in keys
        .keys()
        .filter(|key| *key != NAME && *key != DESCRIPTION)
    {
        found.push(at(
            &format!("The front matter holds the key `{key}`, and a skill's front matter holds `{NAME}` and `{DESCRIPTION}` alone"),
            "Remove the key: what it says belongs to the index's text",
        ));
    }
    found
}

/// The findings of a guide past the lines or the tokens of its kind.
fn size(guide: &Guide) -> Vec<Finding> {
    let Some((lines, most, name)) = sizes(guide.kind) else {
        return Vec::new();
    };
    let fix = match guide.kind {
        Kind::Index => "Move a part of it to a reference of its own, and link that from the index",
        Kind::Hub | Kind::Reference | Kind::Pattern | Kind::TopFile => {
            "Split it by subject, each part a file of its own that its index links"
        }
        Kind::Card => {
            "Move what the card says at length to the skill or the hub that owns it, and keep the line that points there"
        }
    };
    let mut found = Vec::new();
    let held = guide.text.lines().count();
    if held > lines {
        found.push(Finding::new(
            LINT,
            &guide.path,
            u32::try_from(lines + 1).unwrap_or(u32::MAX),
            &format!("The file holds {held} lines, and {name} holds {lines} at most"),
            fix,
        ));
    }
    let held = tokens(&guide.text);
    if let Some(most) = most.filter(|most| held > *most) {
        found.push(Finding::new(
            LINT,
            &guide.path,
            1,
            &format!(
                "The file holds {} tokens, four characters each, and {name} holds {} at most",
                thousands(held),
                thousands(most)
            ),
            fix,
        ));
    }
    found
}

#[cfg(test)]
mod tests;
