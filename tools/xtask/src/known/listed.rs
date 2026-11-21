// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stage whose findings `known.toml` may hold, wrapped so that a listed
//! finding is not reported and an entry that no longer produces its finding
//! is a finding itself.
//!
//! An entry is judged inside the run of the stage that produces its lint, and
//! only there: a run that did not run that stage cannot call it stale. Inside
//! that run it is judged when its path lies in what the stage covered
//! ([`Covers`]): the crates that the change affects, or every path on a run
//! over the whole workspace; and when the stage reported no failed tool and
//! no fault of its own inputs, a finding under its own name. A change to the
//! list itself runs each such stage over the whole workspace, so that every
//! entry is judged, and a removed one shows its finding again.
//!
//! The wrapper judges no change against a base: it reads the changed set to
//! choose what its stage covers, as `crate::affected` does. Under
//! `verify --all` the changed set is unknown, the stage covers every crate
//! already, and the wrapper widens nothing.

use std::collections::BTreeMap;

use crate::affected::{self, Scope};
use crate::changed::Change;
use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::known::list::{self, Covers, Entry, List, PATH, Producer, fault};
use crate::stage::{Decision, Kind, Stage};
use crate::system::System;

/// Returns `stage` wrapped by the list when `roster` names it as a stage
/// whose findings the list may hold, and `stage` as it is otherwise.
#[must_use]
pub fn listed(stage: Box<dyn Stage>, roster: &[Producer]) -> Box<dyn Stage> {
    match list::producer(roster, stage.name()) {
        Some(producer) => Box::new(Listed { stage, producer }),
        None => stage,
    }
}

/// A stage whose findings the list may hold.
pub struct Listed {
    stage: Box<dyn Stage>,
    producer: Producer,
}

impl Stage for Listed {
    fn name(&self) -> &str {
        self.stage.name()
    }

    fn kind(&self) -> Kind {
        self.stage.kind()
    }

    fn decide(&self, context: &Context) -> Decision {
        if changes_the_list(context) {
            Decision::Run
        } else {
            self.stage.decide(context)
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let widened = widened(context);
        let context = widened.as_ref().unwrap_or(context);
        let outcome = self.stage.run(context, system);
        let roster = std::slice::from_ref(&self.producer);
        judge(
            outcome,
            &list::load(system, &context.root, roster),
            &self.producer,
            context,
            system,
        )
    }

    fn detail(&self, context: &Context) -> Option<String> {
        let widened = widened(context);
        let own = self.stage.detail(widened.as_ref().unwrap_or(context));
        if widened.is_none() {
            return own;
        }
        let why = format!("`{PATH}` changed, so it ran over the whole workspace.");
        Some(own.map_or_else(|| why.clone(), |own| format!("{own} {why}")))
    }
}

/// Returns whether the changed set holds the list: the one place where the
/// wrapper takes the change from the context. It is the changed set, and not
/// the change against the base, since it chooses what a stage covers.
fn changes_the_list(context: &Context) -> bool {
    match &context.change {
        Change::Unknown(_) => false,
        Change::Known { paths, .. } => paths.iter().any(|changed| changed.path == PATH),
    }
}

/// The context of a stage's run when the change touches the list: every
/// crate, as when the changed set is unknown, and the change against the
/// base stays as it was measured, for a stage that judges it. A run whose
/// changed set is unknown already covers every crate, and keeps its own
/// context.
fn widened(context: &Context) -> Option<Context> {
    changes_the_list(context).then(|| {
        let mut widened = context.clone();
        // What a stage judges against its base stays the change as measured.
        widened.measured = Some(context.against().clone());
        widened.change = Change::Unknown(format!("`{PATH}` changed."));
        widened
    })
}

/// The folder of each crate that the change affects, from the root, in the
/// order of the workspace's members; none when it affects the whole
/// workspace, where a stage covers every path, in a crate or in none.
fn crate_folders(context: &Context) -> Option<Vec<String>> {
    let chosen: Vec<String> = match affected::scope(context) {
        Scope::Nothing => Vec::new(),
        Scope::Workspace => return None,
        Scope::Crates(crates) => crates,
    };
    Some(
        context
            .packages
            .iter()
            .filter(|package| chosen.contains(&package.name))
            .map(|package| {
                package
                    .manifest
                    .trim_end_matches("Cargo.toml")
                    .trim_end_matches('/')
                    .to_owned()
            })
            .collect(),
    )
}

/// Removes from `outcome` each finding that an entry of `list` admits, and
/// adds a `[known]` finding for each entry it judges and finds at fault.
#[must_use]
pub fn judge(
    mut outcome: Outcome,
    list: &List,
    producer: &Producer,
    context: &Context,
    system: &dyn System,
) -> Outcome {
    let entries: Vec<&Entry> = list
        .entries
        .iter()
        .filter(|entry| producer.lints.contains(&entry.lint.as_str()))
        .collect();
    if entries.is_empty() {
        return outcome;
    }
    let judged = outcome.failures.is_empty()
        && !outcome
            .findings
            .iter()
            .any(|found| found.lint == producer.stage);
    let folders = match producer.covers {
        Covers::Crates => crate_folders(context),
        Covers::Workspace => None,
    };
    let covered = |path: &str| {
        folders.as_ref().is_none_or(|folders| {
            folders.iter().any(|folder| {
                folder.is_empty() || path == folder || path.starts_with(&format!("{folder}/"))
            })
        })
    };
    let mut texts = Texts::new(context, system, producer);
    let keys: Vec<Option<String>> = outcome
        .findings
        .iter()
        .map(|found| {
            entries
                .iter()
                .any(|entry| entry.lint == found.lint)
                .then(|| texts.key(found))
        })
        .collect();
    let mut admitted = vec![false; keys.len()];
    let mut faults = Vec::new();
    for entry in entries {
        match matching(entry, &keys, &outcome.findings).as_slice() {
            [] if judged && covered(entry.path()) => faults.push(stale(entry, producer)),
            [] => {}
            [one] => {
                let (admits, slack) = admission(entry, outcome.findings.get(*one));
                if let Some(slot) = admitted.get_mut(*one) {
                    *slot = admits;
                }
                faults.extend(slack);
            }
            many => faults.push(ambiguous(entry, many.len())),
        }
    }
    let mut kept = admitted.iter();
    outcome
        .findings
        .retain(|_| kept.next().is_some_and(|admitted| !admitted));
    outcome.findings.extend(faults);
    outcome
}

/// The places in `findings` of each finding of the entry's lint whose key is
/// the entry's.
fn matching(entry: &Entry, keys: &[Option<String>], findings: &[Finding]) -> Vec<usize> {
    keys.iter()
        .zip(findings)
        .enumerate()
        .filter(|(_, (key, found))| key.as_ref() == Some(&entry.key) && found.lint == entry.lint)
        .map(|(at, _)| at)
        .collect()
}

/// Whether `entry` admits the one finding its key matches, and the fault of
/// a size that it admits above what the finding reports. A finding of sizes
/// past the size admitted stays reported.
fn admission(entry: &Entry, found: Option<&Finding>) -> (bool, Option<Finding>) {
    let Some(admits) = entry.size else {
        return (true, None);
    };
    match found.and_then(|found| size_of(&found.message)) {
        Some(size) if size <= admits => (true, (size < admits).then(|| slack(entry, size))),
        Some(_) | None => (false, None),
    }
}

/// Returns the size that a finding of a lint of sizes reports: the number
/// after `holds`, as such a finding words it.
#[must_use]
pub fn size_of(message: &str) -> Option<u64> {
    let (_, after) = message.split_once("holds ")?;
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// Reads each file a finding points at once, to give the finding its key.
struct Texts<'a> {
    context: &'a Context,
    system: &'a dyn System,
    producer: &'a Producer,
    read: BTreeMap<String, Option<String>>,
}

impl<'a> Texts<'a> {
    fn new(context: &'a Context, system: &'a dyn System, producer: &'a Producer) -> Self {
        Self {
            context,
            system,
            producer,
            read: BTreeMap::new(),
        }
    }

    /// The key of a finding: its path for a lint of sizes; else its path,
    /// `: `, and its line's text, trimmed. A line that cannot be read gives
    /// a key that no entry holds.
    fn key(&mut self, found: &Finding) -> String {
        if self.producer.sized.contains(&found.lint.as_str()) {
            return found.path.clone();
        }
        let (context, system) = (self.context, self.system);
        let text = self
            .read
            .entry(found.path.clone())
            .or_insert_with(|| system.read(&context.root.join(&found.path)).ok());
        let line = text.as_deref().and_then(|text| {
            let at = usize::try_from(found.line.saturating_sub(1)).ok()?;
            text.lines().nth(at)
        });
        format!("{}: {}", found.path, line.unwrap_or_default().trim())
    }
}

fn stale(entry: &Entry, producer: &Producer) -> Finding {
    fault(
        entry.line,
        &format!(
            "The entry `{}` matches no finding of `{}`, so the finding it records is gone.",
            entry.name(),
            producer.stage
        ),
        "Remove the entry from `known.toml`.",
    )
}

fn slack(entry: &Entry, size: u64) -> Finding {
    fault(
        entry.line,
        &format!(
            "The entry `{}` admits a size of {}, and the finding reports {size}.",
            entry.name(),
            entry.size.unwrap_or_default()
        ),
        &format!("Lower `size` to {size}, so that it cannot grow back unseen."),
    )
}

fn ambiguous(entry: &Entry, count: usize) -> Finding {
    fault(
        entry.line,
        &format!(
            "The entry `{}` matches {count} findings of `{}` whose lines read the same, so it names no one of them and admits none.",
            entry.name(),
            entry.lint
        ),
        "Make the lines differ, or fix the findings: a key names one finding.",
    )
}

#[cfg(test)]
mod tests {
    use super::size_of;

    /// The size of a finding of sizes is the number after `holds`.
    ///
    /// Scenario: two messages that state a size after `holds`, and one that
    /// states none.
    ///
    /// Expected behavior:
    /// - 612 and 16 are read from the first two;
    /// - the third gives no size.
    #[test]
    fn the_size_of_a_finding_of_sizes_is_the_number_after_holds() {
        assert_eq!(
            size_of("The file holds 612 lines, and a file holds 500 at most."),
            Some(612)
        );
        assert_eq!(
            size_of("The folder holds 16 files, and a folder holds 15 at most."),
            Some(16)
        );
        assert_eq!(size_of("A finding with no size."), None);
    }
}
