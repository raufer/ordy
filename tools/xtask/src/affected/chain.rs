// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a chain of `join` leads from the crate's folder: the steps that
//! are followed, the step that ends it, and what makes it a read that no
//! form follows. [`crate::affected::follow`] states the forms, and names
//! what starts a chain.

use crate::affected::follow::{MOVES, Reach, Unfollowed, walked};
use crate::affected::given::{literal, split, unbracketed};
use crate::syntax::copy::slice;
use crate::syntax::found::Match;

/// Names what a path starts from.
pub(super) enum Start<'a> {
    /// The crate's folder by itself, which names no path until a `join` is
    /// given a literal.
    Folder(&'a str),
    /// The crate's folder with literals after it, as one text: where they
    /// lead.
    Text(Reach),
}

/// Holds where a path starts in the file.
#[derive(Clone, Copy)]
pub(super) struct Place {
    /// The call that it starts from.
    pub(super) span: (u64, u64),
    /// The statement that holds that call, when the rule gave one.
    pub(super) statement: Option<(u64, u64)>,
}

/// Where the chain of `join` leads that starts at `place`, the place of
/// what it starts from.
pub(super) fn chained(start: &Start<'_>, place: Place, joins: &[&Match], source: &str) -> Reach {
    let span = place.span;
    let mut holders: Vec<&Match> = joins
        .iter()
        .copied()
        .filter(|join| {
            join.item
                .is_some_and(|(start, end)| start <= span.0 && span.1 <= end)
        })
        .collect();
    holders.sort_by_key(|join| join.item.map_or(0, |(start, end)| end - start));
    let (Some(first), Some(last)) = (holders.first(), holders.last()) else {
        // No `join` is called on it where it stands.
        return match start {
            Start::Text(led) if !moved(source, place.statement, span) => led.clone(),
            Start::Text(_) | Start::Folder(_) => Reach::Unfollowed(Unfollowed::Folder),
        };
    };
    let from = match start {
        Start::Folder(own) => *own,
        Start::Text(Reach::To(path)) => path.as_str(),
        Start::Text(led) => return led.clone(),
    };
    let base = first
        .item
        .map_or("", |(start, end)| slice(source, start, end));
    // The chain: from what the first `join` is called on to the last.
    let chain = (first.item.map_or(span.0, |(start, _)| start), last.end);
    if !makes_a_path(base, slice(source, span.0, span.1)) || moved(source, place.statement, chain) {
        return Reach::Unfollowed(Unfollowed::Folder);
    }
    let mut steps: Vec<String> = Vec::new();
    // Whether a step that is no literal has ended what is followed.
    let mut ended = false;
    let mut before = first.item;
    for join in holders {
        if join.item != before {
            // Another method stands between two of `join`.
            return Reach::Unfollowed(Unfollowed::Folder);
        }
        before = Some((join.start, join.end));
        let given = join
            .value
            .and_then(|(start, end)| unbracketed(slice(source, start, end)))
            .and_then(split);
        let step = match given.as_deref() {
            Some([one]) => literal(one),
            Some(_) | None => None,
        };
        match step {
            Some(step) if !ended => steps.push(step),
            // A literal after the end that climbs is seen, and is no step
            // that descends.
            Some(step) if climbs(&step) => return Reach::Unfollowed(Unfollowed::Folder),
            Some(_) => {}
            // No literal stands before a first step from the folder alone.
            None if steps.is_empty() && matches!(start, Start::Folder(_)) => {
                return Reach::Unfollowed(Unfollowed::Folder);
            }
            None => ended = true,
        }
    }
    let steps: Vec<&str> = steps.iter().map(String::as_str).collect();
    walked(from, &steps)
}

/// Whether the step `step` may lead out of the folder that it is joined
/// to: one of its parts is `..`, or it is absolute and starts anew.
fn climbs(step: &str) -> bool {
    step.starts_with('/') || step.split('/').any(|part| part == "..")
}

/// Whether a method of [`MOVES`] is named in the statement at `statement`,
/// before the chain at `chain` or after it: as a method, `.name`, or by a
/// path, `::name`, called or not. What stands in the chain itself, its
/// literals among it, is not read; and with no statement known, none is
/// named.
fn moved(source: &str, statement: Option<(u64, u64)>, chain: (u64, u64)) -> bool {
    let Some((start, end)) = statement else {
        return false;
    };
    let named = |text: &str, name: &str| {
        text.match_indices(name).any(|(at, found)| {
            let before = text.get(..at).unwrap_or_default().trim_end();
            let before = before.strip_suffix("r#").unwrap_or(before);
            let after = text.get(at + found.len()..).unwrap_or_default();
            let whole =
                !after.starts_with(|letter: char| letter.is_alphanumeric() || letter == '_');
            whole && (before.ends_with('.') || before.ends_with("::"))
        })
    };
    [slice(source, start, chain.0), slice(source, chain.1, end)]
        .iter()
        .any(|text| MOVES.iter().any(|name| named(text, name)))
}

/// Whether `base`, the value that the first `join` is called on, is the
/// crate's folder as a path: `Path::new` or `PathBuf::from`, by any path,
/// given `root` alone, with or without a `&`.
fn makes_a_path(base: &str, root: &str) -> bool {
    let squeezed = |text: &str| -> String {
        text.chars()
            .filter(|letter| !letter.is_whitespace())
            .collect()
    };
    let (base, root) = (squeezed(base), squeezed(root));
    let Some(maker) = base
        .strip_suffix(')')
        .and_then(|rest| rest.strip_suffix(root.as_str()))
        .map(|rest| rest.strip_suffix('&').unwrap_or(rest))
        .and_then(|rest| rest.strip_suffix('('))
    else {
        return false;
    };
    ["Path::new", "PathBuf::from"].iter().any(|known| {
        maker
            .strip_suffix(known)
            .is_some_and(|path| path.is_empty() || path.ends_with("::"))
    })
}
