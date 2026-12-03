// SPDX-License-Identifier: MIT OR Apache-2.0
//! The next actions of a question: each made from what the application found, a file of the graph or a package, and only where a command line carries it as it is written (section 5 of `docs/spec/questions.md`).

use ::run::{Found, Refused};
use formats::{Chain, LISTED, NextAction, PROGRAM, Reason, Selection};

use crate::Tree;

use super::leaf::Of;

/// Returns whether `text` is carried by a command line as it is written:
/// letters and digits of ASCII, `/`, `.`, `_` and `-` alone, with no part
/// that opens with `-`.
fn plain(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "/._-".contains(letter))
        && text.split('/').all(|part| !part.starts_with('-'))
}

/// Returns a node as a selector writes it, where a command line carries
/// it as it is written: `ext:` and a package's name, or `//` and a file's
/// path; `node` is a node as an answer writes it, a path or `ext:` and a
/// name.
fn written(node: &str) -> Option<String> {
    match node.strip_prefix("ext:") {
        Some(name) => plain(name).then(|| node.to_owned()),
        None => plain(node).then(|| format!("//{node}")),
    }
}

/// Returns `found`, a node as a selector writes it that the application
/// found, where a command line carries it as it is written.
fn carried(found: &str) -> Option<String> {
    let (prefix, rest) = found
        .strip_prefix("//")
        .map(|path| ("//", path))
        .or_else(|| found.strip_prefix("ext:").map(|name| ("ext:", name)))?;
    plain(rest).then(|| format!("{prefix}{rest}"))
}

/// Returns the next action that runs `words` after the program's name, for `why`.
fn action(words: &str, why: &str) -> NextAction {
    NextAction::new(format!("{PROGRAM} {words}"), why)
}

/// Returns the next actions after `why` answered `chain`, whose sets name what `found` holds.
pub(crate) fn after_why(chain: &Chain, found: &Found) -> Vec<NextAction> {
    let mut next = Vec::new();
    if let Some(proof) = &chain.chain {
        let end = written(&proof.end);
        let start = written(&proof.start);
        let step = proof.hops.first().and_then(|hop| written(&hop.imports));
        if let (true, Some(start), Some(end), Some(step)) =
            (proof.hops.len() >= 2, &start, &end, &step)
        {
            next.push(action(
                &format!("why {start} --to {end} --avoiding {step}"),
                "Find another route, one that does not pass through the chain's first step.",
            ));
        }
        next.extend(end.map(|end| {
            action(
                &format!("dependents {end}"),
                "List what can load the chain's end.",
            )
        }));
    } else {
        next.extend(found.asked.as_deref().and_then(carried).map(|start| {
            action(
                &format!("reach {start}"),
                "List what the first set can load.",
            )
        }));
        next.extend(found.to.as_deref().and_then(carried).map(|end| {
            action(
                &format!("dependents {end}"),
                "List what can load the second set.",
            )
        }));
    }
    next.push(Tree::describing(Of::Why.path()));
    next
}

/// Returns the next actions after `of`, `reach` or `dependents`, answered `selection`, whose set names what `found` holds, asked up to the point `when`.
pub(crate) fn after_members(of: Of, selection: &Selection, found: &Found) -> Vec<NextAction> {
    let mut next = Vec::new();
    let truncated = selection.files.all().len() > LISTED;
    if let (true, Some(asked)) = (truncated, found.asked.as_deref().and_then(carried)) {
        let point = if selection.when == "mentioned" {
            String::new()
        } else {
            format!(" --when {}", selection.when)
        };
        for kind in ["source", "test"] {
            next.push(action(
                &format!("{} {asked}{point} --only kind:{kind}", of.path()),
                &format!("Keep only the {kind} files of the answer, which is cut at {LISTED}."),
            ));
        }
    }
    next.push(Tree::describing(of.path()));
    next
}

/// Returns the next actions after `of` was refused as `refused` says: after a set that names nothing, the same question of each of the nearest files; then the description of the leaf, and the list of every leaf.
pub(crate) fn after_refusal(of: Of, refused: &Refused) -> Vec<NextAction> {
    let mut next = Vec::new();
    if refused.refusal.known() == Some(Reason::NamesNothing) {
        let second = refused
            .refusal
            .details()
            .get("option")
            .is_some_and(|option| option == "--to");
        let leaf = match of {
            Of::Why if second => Of::Dependents,
            Of::Why => Of::Reach,
            Of::Reach | Of::Dependents => of,
        };
        next.extend(refused.nearest.iter().filter_map(|path| {
            written(path).map(|file| {
                action(
                    &format!("{} {file}", leaf.path()),
                    "Ask of this file of the graph, among those nearest to the set that names nothing.",
                )
            })
        }));
    }
    next.push(Tree::describing(of.path()));
    next.push(Tree::listing());
    next
}
