// SPDX-License-Identifier: MIT OR Apache-2.0
//! `WORD-003`: a word that one hub's `## Language` owns is owned by no other
//! hub, so that one concept has one word and one home.
//!
//! The lint reads the hubs alone, and no code: every hub's owned words, as
//! [`crate::stages::guides::words`] reads them. A word that two hubs own, or
//! that one hub owns twice, is a finding at each place that owns it, which
//! names the others. A `## Language` whose form cannot be read is a finding
//! of this lint too, since a section that is not read could own any word:
//! a list of an `Owns` list's form under another paragraph among them. An
//! item nested under an owned word's item owns nothing, and is no finding.
//!
//! What a clash means is the hubs' to settle: a second hub that means the
//! same idea reads the word from its owner; a foreign tool's own word and a
//! word in its plain sense are not owned; and a hub that means something
//! else by the word, which a reader could mistake, takes another word.

use std::collections::BTreeMap;

use pulldown_cmark::Options;

use crate::finding::Finding;
use crate::stages::guides::Scope;
use crate::stages::guides::markdown::blocks;
use crate::stages::guides::tree::{Tree, hub_folder, hub_path};
use crate::stages::guides::words::{self, Unread};

/// The lint's id.
pub const LINT: &str = "WORD-003";

/// How a `## Language` states what it owns, as a fix says it.
const FORM: &str = "Write `Owns:` on a line of its own and, after it, a list whose items each open with the owned word in bold and a colon; or `Owns: no word.` where the part owns none";

/// Returns `WORD-003`'s findings: over every hub's words, each finding at a
/// hub that `scope` judges.
#[must_use]
pub fn findings(tree: &Tree, scope: &Scope) -> Vec<Finding> {
    let mut found = Vec::new();
    // Each owned word, with every place that owns it: a hub's path and a line.
    let mut owners: BTreeMap<String, Vec<(String, u32)>> = BTreeMap::new();
    for (folder, text) in &tree.hubs {
        let path = hub_path(folder);
        let Some(language) = words::read(&blocks::read(text, Options::empty())) else {
            continue;
        };
        for (line, word) in language.owned {
            owners.entry(word).or_default().push((path.clone(), line));
        }
        if scope.covers(folder) {
            found.extend(
                language
                    .unread
                    .iter()
                    .map(|(line, unread)| unreadable(&path, *line, *unread)),
            );
        }
    }
    for (word, places) in owners.iter().filter(|(_, places)| places.len() > 1) {
        for (index, (path, line)) in places.iter().enumerate() {
            if !hub_folder(path).is_some_and(|folder| scope.covers(folder)) {
                continue;
            }
            let others: Vec<String> = places
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, (other, at))| format!("`{other}`, line {at}"))
                .collect();
            found.push(Finding::new(
                LINT,
                path,
                *line,
                &format!(
                    "The word `{word}` is owned here and by {}, and a word has one owner",
                    others.join(" and by ")
                ),
                "Keep the word with one owner: a hub that means the same idea reads the word from its owner, and a hub that means something else takes another word; a foreign tool's own word and a word in its plain sense are not owned",
            ));
        }
    }
    found.sort();
    found
}

/// The finding of a form of `## Language` that the lint cannot read.
fn unreadable(path: &str, line: u32, unread: Unread) -> Finding {
    let what = match unread {
        Unread::NoStatement => {
            "`## Language` holds no `Owns` statement, so the lint cannot read which words the part owns"
        }
        Unread::Statement => {
            "This `Owns` statement is in no form that the lint reads, so the words it owns are unknown"
        }
        Unread::NoList => "No list follows this `Owns:`, so the words it owns are unknown",
        Unread::Item => {
            "This item of an `Owns` list does not open with a word in bold and a colon after it, so the word it owns is unknown"
        }
        Unread::List => {
            return Finding::new(
                LINT,
                path,
                line,
                "This list has the form of an `Owns` list, each item opening with bold text and a colon, and the paragraph before it is not `Owns:`, so whether the part owns its words is unknown",
                "Put the items under a line that is `Owns:` and nothing else, where the part owns the words; or write them in another form, where it does not",
            );
        }
    };
    Finding::new(LINT, path, line, what, FORM)
}

#[cfg(test)]
mod tests;
