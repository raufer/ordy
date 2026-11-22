// SPDX-License-Identifier: MIT OR Apache-2.0
//! The always-loaded set, as `GUIDE-002` holds it: what an agent reads
//! when it starts, whatever it works on.
//!
//! The set is the root hub, whose class gives its allowance
//! ([`crate::stages::guides::allowance`]); the rule cards, which hold 1,000
//! tokens together; and the skills' descriptions, which hold 3,000 tokens
//! together. A token is four characters, rounded up, of the cards' whole
//! text and of each description as the parser of YAML reads it, without
//! the line end that a block of YAML adds: a character, never a byte. A
//! description that cannot be read counts for nothing here, and is
//! `GUIDE-004`'s finding.

use crate::finding::Finding;
use crate::stages::guides::allowance::{LINT, thousands};
use crate::stages::guides::roster::{Guide, Kind};
use crate::stages::guides::skills::front;

/// The most tokens that the rule cards hold together.
pub const CARDS: usize = 1_000;

/// The most tokens that the skills' descriptions hold together.
pub const DESCRIPTIONS: usize = 3_000;

/// Returns the findings of the always-loaded set among `guides`.
#[must_use]
pub fn findings(guides: &[Guide]) -> Vec<Finding> {
    let cards: Vec<(&str, usize)> = guides
        .iter()
        .filter(|guide| guide.kind == Kind::Card)
        .map(|guide| (guide.path.as_str(), guide.text.chars().count()))
        .collect();
    let descriptions: Vec<(&str, usize)> = guides
        .iter()
        .filter(|guide| guide.kind == Kind::Index)
        .filter_map(|guide| {
            let front = front::read(guide);
            let held = front.description()?.chars().count();
            Some((guide.path.as_str(), held))
        })
        .collect();
    let mut found = Vec::new();
    found.extend(over(
        &cards,
        CARDS,
        "The rule cards hold",
        "this card is the largest",
        "Move what a card says at length to the skill or the hub that owns it, and keep the line that points there",
    ));
    found.extend(over(
        &descriptions,
        DESCRIPTIONS,
        "The skills' descriptions hold",
        "this skill's is the longest",
        "Shorten a description to what the skill covers and when to open it: the index says the rest",
    ));
    found
}

/// The finding of the files of `held`, each with its characters, that hold
/// more than `allowed` tokens together: at the one that holds the most, the
/// first of them by path.
fn over(
    held: &[(&str, usize)],
    allowed: usize,
    subject: &str,
    largest: &str,
    fix: &str,
) -> Option<Finding> {
    let tokens = held
        .iter()
        .map(|(_, characters)| characters)
        .sum::<usize>()
        .div_ceil(4);
    let (path, most) = held
        .iter()
        .rev()
        .max_by_key(|(_, characters)| *characters)?;
    (tokens > allowed).then(|| {
        Finding::new(
            LINT,
            path,
            1,
            &format!(
                "{subject} {} tokens together, four characters each, over the {} that an agent always reads of them; {largest}, with {}",
                thousands(tokens),
                thousands(allowed),
                thousands(most.div_ceil(4))
            ),
            fix,
        )
    })
}

#[cfg(test)]
mod tests;
