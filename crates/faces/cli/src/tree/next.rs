// SPDX-License-Identifier: MIT OR Apache-2.0
//! The next actions that the tree offers: each a command made from the tree, never from the caller's words.

use formats::{NextAction, PROGRAM};

use crate::{DESCRIBE, Tree};

impl Tree {
    /// Returns the next action that lists every leaf of the tree.
    #[must_use]
    pub fn listing() -> NextAction {
        NextAction::new(
            format!("{PROGRAM} {DESCRIBE}"),
            "List every leaf of the tree, and the options that every command takes.",
        )
    }

    /// Returns the next action that describes the leaf at `path`.
    #[must_use]
    pub fn describing(path: &str) -> NextAction {
        NextAction::new(
            format!("{PROGRAM} {DESCRIBE} {path}"),
            format!("Describe `{path}`: its template, its parameters and its refusals."),
        )
    }

    /// Returns the next actions of a refusal of `asked`, which names no leaf: the description of each of the nearest leaves, then the list of every leaf.
    #[must_use]
    pub fn near(&self, asked: &str) -> Vec<NextAction> {
        let mut next_actions: Vec<NextAction> = self
            .nearest(asked)
            .into_iter()
            .map(|path| {
                NextAction::new(
                    format!("{PROGRAM} {DESCRIBE} {path}"),
                    format!("Describe `{path}`, the leaf nearest to what was asked."),
                )
            })
            .collect();
        next_actions.push(Self::listing());
        next_actions
    }
}
