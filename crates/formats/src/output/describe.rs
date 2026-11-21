// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `describe` returns: the tree, or one leaf of it.

use serde_json::{Map, Value, json};

use crate::Reason;

/// What a leaf does to what it works on: exactly one of three, in order of consequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Effect {
    /// The leaf reads, and changes nothing.
    Read,
    /// The leaf writes something that can be written again or removed.
    Write,
    /// The leaf does something that cannot be undone.
    Destructive,
}

impl Effect {
    /// Every effect, in order of consequence.
    pub const ALL: [Self; 3] = [Self::Read, Self::Write, Self::Destructive];

    /// Returns the effect's name, which is how the line spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Destructive => "destructive",
        }
    }
}

/// A leaf of the tree, by its path and its description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    /// The leaf's path in the tree.
    pub path: String,
    /// What the leaf does, in a sentence.
    pub description: String,
}

/// An option that every command takes, by its name and its description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeOption {
    /// The option, as a command line gives it, such as `--human`.
    pub name: String,
    /// What the option asks for, in a sentence.
    pub description: String,
}

/// The command tree: every leaf, and the options that every command takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    /// Each leaf, in the order of the tree.
    pub leaves: Vec<TreeEntry>,
    /// Each option that every command takes.
    pub options: Vec<TreeOption>,
}

/// What a leaf of the command tree declares: what `describe <path>` and `<path> --help` return, and what the census checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    /// The leaf's path in the tree: lower-case words of letters, digits and hyphens, one space apart.
    pub path: String,
    /// What the leaf does, in a sentence.
    pub description: String,
    /// The call, with each parameter written `<name>` and each optional part in square brackets.
    pub template: String,
    /// The JSON Schema of the leaf's `args`.
    pub parameters: Map<String, Value>,
    /// The JSON Schema of the leaf's `result`.
    pub result: Map<String, Value>,
    /// Commands that run as they are written.
    pub examples: Vec<String>,
    /// What the leaf does to what it works on.
    pub effect: Effect,
    /// The refusals that a command line to this leaf can meet.
    pub errors: Vec<Reason>,
}

/// What `describe` returns: one object whose one key names what it describes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Description {
    /// The command tree.
    Tree(Tree),
    /// One leaf of the tree.
    Leaf(Box<Leaf>),
}

impl Description {
    /// The key of the tree.
    pub const TREE: &'static str = "tree";
    /// The key of a leaf.
    pub const LEAF: &'static str = "leaf";

    /// Returns the key that names what the description describes.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Tree(_) => Self::TREE,
            Self::Leaf(_) => Self::LEAF,
        }
    }

    /// Returns the description as a JSON value: the `result` of `describe`.
    #[must_use]
    pub fn value(&self) -> Value {
        let described = match self {
            Self::Tree(tree) => {
                let leaves: Vec<Value> = tree
                    .leaves
                    .iter()
                    .map(|leaf| json!({ "path": leaf.path, "description": leaf.description }))
                    .collect();
                let options: Vec<Value> = tree
                    .options
                    .iter()
                    .map(|option| json!({ "name": option.name, "description": option.description }))
                    .collect();
                json!({ "leaves": leaves, "options": options })
            }
            Self::Leaf(leaf) => {
                let errors: Vec<Value> = leaf
                    .errors
                    .iter()
                    .map(|reason| {
                        json!({
                            "reason": reason.name(),
                            "code": reason.code().name(),
                            "exit_class": reason.code().exit_class().number(),
                            "fix": reason.fix(),
                        })
                    })
                    .collect();
                json!({
                    "path": leaf.path,
                    "description": leaf.description,
                    "template": leaf.template,
                    "parameters": leaf.parameters,
                    "result": leaf.result,
                    "examples": leaf.examples,
                    "effect": leaf.effect.name(),
                    "errors": errors,
                })
            }
        };
        let mut keyed = Map::new();
        keyed.insert(self.key().to_owned(), described);
        Value::Object(keyed)
    }
}
