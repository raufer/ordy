// SPDX-License-Identifier: MIT OR Apache-2.0
//! The next actions of a question: each the question as it was asked, changed only where it narrows its answer or moves on to the next question, and each made from what the program found and wrote, only where a command line carries it as it is written (section 5 of `docs/spec/questions.md`).

use ::run::{Found, Given, Posed, Refused};
use formats::{Chain, LISTED, NextAction, PROGRAM, Reason, Selection};

use crate::Tree;

use super::leaf::Of;

/// Returns whether `text` is one word that a command line carries as it
/// is written: letters and digits of ASCII, `/`, `.`, `_`, `-` and `:`
/// alone, with no part that opens with `-`.
fn bare(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "/._-:".contains(letter))
        && text.split('/').all(|part| !part.starts_with('-'))
}

/// Returns `set`, a canonical form that the program wrote, as one word of
/// a command line: as it is where it is [`bare`], and else in single
/// quotes where it holds only printable characters of ASCII and no single
/// quote; nothing otherwise, so that a shell reads the word as written.
fn word(set: &str) -> Option<String> {
    if bare(set) {
        return Some(set.to_owned());
    }
    let quoted = !set.is_empty()
        && set
            .chars()
            .all(|letter| matches!(letter, ' '..='~') && letter != '\'');
    quoted.then(|| format!("'{set}'"))
}

/// Returns a node as a selector writes it, where a command line carries
/// it as it is written: `ext:` and a package's name, or `//` and a file's
/// path; `node` is a node as an answer writes it, a path or `ext:` and a
/// name.
fn written(node: &str) -> Option<String> {
    let set = if node.starts_with("ext:") {
        node.to_owned()
    } else {
        format!("//{node}")
    };
    bare(&set).then_some(set)
}

/// Returns `found`, a node as a selector writes it that the program
/// found, where a command line carries it as it is written.
fn carried(found: &str) -> Option<String> {
    bare(found).then(|| found.to_owned())
}

/// The options that a next action gives, each as one word that the
/// program wrote: the point, and the sets to avoid, to keep and to drop.
#[derive(Clone, Debug, Default)]
struct Options {
    /// The point.
    when: Option<String>,
    /// The set to avoid.
    avoiding: Option<String>,
    /// The set kept.
    only: Option<String>,
    /// The set dropped.
    exclude: Option<String>,
}

impl Options {
    /// Returns the options of the question as `given` gives them, where a
    /// command line carries each; nothing where one cannot be carried.
    fn of(given: &Given) -> Option<Self> {
        let each = |set: Option<&String>| {
            set.map(|set| word(set))
                .map_or(Some(None), |word| word.map(Some))
        };
        Some(Self {
            when: each(given.when.as_ref())?,
            avoiding: each(given.avoiding.as_ref())?,
            only: each(given.only.as_ref())?,
            exclude: each(given.exclude.as_ref())?,
        })
    }

    /// Returns the options that carry on to a question that moves on: the
    /// point and the set to avoid, but not the sets that narrow this
    /// answer alone.
    fn moving_on(&self) -> Self {
        Self {
            when: self.when.clone(),
            avoiding: self.avoiding.clone(),
            only: None,
            exclude: None,
        }
    }

    /// Returns the options as the words of a command line, each opening
    /// with a space.
    fn words(&self) -> String {
        [
            ("--when", &self.when),
            ("--avoiding", &self.avoiding),
            ("--only", &self.only),
            ("--exclude", &self.exclude),
        ]
        .into_iter()
        .filter_map(|(option, value)| value.as_ref().map(|value| format!(" {option} {value}")))
        .collect()
    }
}

/// Returns the next action that runs `words` after the program's name, for `why`.
fn action(words: &str, why: &str) -> NextAction {
    NextAction::new(format!("{PROGRAM} {words}"), why)
}

/// Returns the set to avoid of the route that does not pass through
/// `step`: `step`, with the set that was asked to be avoided where one was.
fn avoiding_too(asked: Option<&str>, step: &str) -> Option<String> {
    match asked {
        None => Some(step.to_owned()),
        Some(set) if bare(set) => word(&format!("{set} union {step}")),
        Some(set) => word(&format!("({set}) union {step}")),
    }
}

/// Returns the next actions after `why` answered `chain`, whose sets name what `found` holds.
pub(crate) fn after_why(chain: &Chain, found: &Found) -> Vec<NextAction> {
    let mut next = Vec::new();
    let options = Options::of(&found.given);
    if let (Some(proof), Some(options)) = (&chain.chain, &options) {
        let end = written(&proof.end);
        let start = written(&proof.start);
        let step = proof.hops.first().and_then(|hop| written(&hop.imports));
        let asked = found.given.avoiding.as_deref();
        let around = step.as_deref().and_then(|step| avoiding_too(asked, step));
        if let (true, Some(start), Some(end), Some(around)) =
            (proof.hops.len() >= 2, &start, &end, around)
        {
            let options = Options {
                avoiding: Some(around),
                ..options.clone()
            };
            next.push(action(
                &format!("why {start} --to {end}{}", options.words()),
                "Find another route, one that also avoids the chain's first step.",
            ));
        }
        next.extend(end.map(|end| {
            action(
                &format!("dependents {end}{}", options.moving_on().words()),
                "List what can load the chain's end.",
            )
        }));
    } else if let Some(options) = &options {
        let moving_on = options.moving_on().words();
        next.extend(found.asked.as_deref().and_then(carried).map(|start| {
            action(
                &format!("reach {start}{moving_on}"),
                "List what the first set can load.",
            )
        }));
        next.extend(found.to.as_deref().and_then(carried).map(|end| {
            action(
                &format!("dependents {end}{moving_on}"),
                "List what can load the second set.",
            )
        }));
    }
    next.push(Tree::describing(Of::Why.path()));
    next
}

/// Returns the set kept by the question narrowed to the files of `kind`,
/// where the set that it was asked to keep, `only`, does not already keep
/// those files alone or none of them.
fn narrowed(only: Option<&str>, kind: &str) -> Option<String> {
    let files = format!("kind:{kind}");
    match only {
        None => Some(files),
        Some(set) if set.starts_with("kind:") => None,
        Some(set) if bare(set) => word(&format!("{set} intersect {files}")),
        Some(set) => word(&format!("({set}) intersect {files}")),
    }
}

/// Returns the next actions after `of`, `reach` or `dependents`, answered `selection`, whose set names what `found` holds.
pub(crate) fn after_members(of: Of, selection: &Selection, found: &Found) -> Vec<NextAction> {
    let mut next = Vec::new();
    let truncated = selection.files.total() > LISTED;
    let asked = found.asked.as_deref().and_then(carried);
    if let (true, Some(asked), Some(options)) = (truncated, asked, Options::of(&found.given)) {
        for kind in ["source", "test"] {
            let Some(only) = narrowed(found.given.only.as_deref(), kind) else {
                continue;
            };
            let options = Options {
                only: Some(only),
                ..options.clone()
            };
            next.push(action(
                &format!("{} {asked}{}", of.path(), options.words()),
                &format!("Keep only the {kind} files of the answer, which is cut at {LISTED}."),
            ));
        }
    }
    next.push(Tree::describing(of.path()));
    next
}

/// Returns `posed` with the part that the refused option names, `option`,
/// given `name` in place of what was asked: the leaf's words and options,
/// each as a command line carries it; nothing where one cannot be carried.
fn asked_again(of: Of, posed: &Posed, option: &str, name: &str) -> Option<String> {
    let mut given = posed.given.clone();
    let mut asked = posed.asked.clone();
    let mut to = posed.to.clone();
    match option {
        "--to" => to = Some(name.to_owned()),
        "--avoiding" => given.avoiding = Some(name.to_owned()),
        "--only" => given.only = Some(name.to_owned()),
        "--exclude" => given.exclude = Some(name.to_owned()),
        _ => name.clone_into(&mut asked),
    }
    let options = Options::of(&given)?;
    let to = match (of, to) {
        (Of::Why, Some(to)) => format!(" --to {}", word(&to)?),
        (Of::Why, None) => return None,
        (Of::Reach | Of::Dependents, _) => String::new(),
    };
    Some(format!(
        "{} {}{to}{}",
        of.path(),
        word(&asked)?,
        options.words()
    ))
}

/// Returns the next actions after `of` was refused as `refused` says: after a set that names nothing, the same question with that set in place of each of the names nearest to it; then the description of the leaf, and the list of every leaf.
pub(crate) fn after_refusal(of: Of, refused: &Refused) -> Vec<NextAction> {
    let mut next = Vec::new();
    if let (Some(Reason::NamesNothing), Some(posed), Some(option)) = (
        refused.refusal.known(),
        &refused.posed,
        refused
            .refusal
            .details()
            .get("option")
            .and_then(|option| option.as_str()),
    ) {
        next.extend(refused.nearest.iter().filter_map(|nearest| {
            let name = written(nearest)?;
            asked_again(of, posed, option, &name).map(|words| {
                action(
                    &words,
                    "Ask the same question of this name of the graph, among those nearest to the set that names nothing.",
                )
            })
        }));
    }
    next.push(Tree::describing(of.path()));
    next.push(Tree::listing());
    next
}
