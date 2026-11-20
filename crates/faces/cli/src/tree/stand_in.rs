// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree of stand-in leaves, for the tests of this crate: each leaf has a path, and returns the words it was given.

use formats::{Effect, Leaf, Outcome};
use serde_json::{Map, Value, json};

use crate::{Command, Ran, Tree};

/// Returns the words of a stand-in leaf as its one argument, `words`.
fn resolve(words: &[String]) -> Map<String, Value> {
    let mut args = Map::new();
    args.insert("words".to_owned(), json!(words));
    args
}

/// Runs a stand-in leaf: it returns its arguments as its result, and offers no next action.
fn run(_: &Tree, args: Map<String, Value>) -> Ran {
    let result = Value::Object(args.clone());
    (Outcome::Result { args, result }, Vec::new())
}

/// Returns a tree whose leaves have `paths`, in their order.
pub(crate) fn stand_in(paths: &[&str]) -> Tree {
    Tree::new(
        paths
            .iter()
            .map(|path| {
                let leaf = Leaf {
                    path: (*path).to_owned(),
                    description: "A stand-in leaf.".to_owned(),
                    template: format!("importa {path}"),
                    parameters: Map::new(),
                    result: Map::new(),
                    examples: Vec::new(),
                    effect: Effect::Read,
                    errors: Vec::new(),
                };
                Command::new(leaf, resolve, run)
            })
            .collect(),
    )
}
