// SPDX-License-Identifier: MIT OR Apache-2.0
//! A leaf as a command, and the tree that holds every one.

use formats::{Leaf, NextAction, Outcome, Reason};
use serde_json::{Map, Value};

/// The path of the leaf that describes the tree, which the bare program and `--help` answer with.
pub const DESCRIBE: &str = "describe";

/// The option that asks for the rendering for a person.
pub const HUMAN: &str = "--human";

/// The option that asks for the description of the command that the command line names.
pub const HELP: &str = "--help";

/// The option that asks for the program's version in place of any command.
pub const VERSION: &str = "--version";

/// The options that every command takes, each with what it asks for.
pub const OPTIONS: [(&str, &str); 3] = [
    (
        HUMAN,
        "Print the rendering for a person in place of the one line.",
    ),
    (
        HELP,
        "Describe the command that the command line names, and do not run it.",
    ),
    (VERSION, "Give the program's version, and run no command."),
];

/// What a leaf gives when it runs: its outcome, and the commands that may follow.
pub type Ran = (Outcome, Vec<NextAction>);

/// How a leaf's own words become its arguments, by name.
pub type Resolve = fn(&[String]) -> Map<String, Value>;

/// How a leaf runs on the tree, with its arguments.
pub type Run = fn(&Tree, Map<String, Value>) -> Ran;

/// A leaf of the tree as the program holds it: what it declares, how its words become arguments, how it runs, and a command line that provokes each refusal it lists.
#[derive(Clone, Debug)]
pub struct Command {
    leaf: Leaf,
    resolve: Resolve,
    run: Run,
    refusing: Vec<(Reason, &'static str)>,
}

impl Command {
    /// Returns the command of `leaf`, whose words `resolve` reads and which `run` runs.
    #[must_use]
    pub const fn new(leaf: Leaf, resolve: Resolve, run: Run) -> Self {
        Self {
            leaf,
            resolve,
            run,
            refusing: Vec::new(),
        }
    }

    /// Returns the command, stating that `line` provokes the refusal `reason`.
    #[must_use]
    pub fn refusing(mut self, reason: Reason, line: &'static str) -> Self {
        self.refusing.push((reason, line));
        self
    }

    /// Returns each command line that the command states will be refused, with its reason.
    #[must_use]
    pub fn refusing_lines(&self) -> &[(Reason, &'static str)] {
        &self.refusing
    }

    /// Returns what the leaf declares.
    #[must_use]
    pub const fn leaf(&self) -> &Leaf {
        &self.leaf
    }

    /// Returns the arguments that the leaf's own `words` give, by name.
    #[must_use]
    pub fn resolve(&self, words: &[String]) -> Map<String, Value> {
        (self.resolve)(words)
    }

    /// Runs the leaf on `tree` with `args`, and returns what it gives.
    #[must_use]
    pub fn run(&self, tree: &Tree, args: Map<String, Value>) -> Ran {
        (self.run)(tree, args)
    }
}

/// The command tree: every leaf, in order.
#[derive(Clone, Debug)]
pub struct Tree {
    commands: Vec<Command>,
}

impl Tree {
    /// Returns the tree of `commands`, in their order.
    #[must_use]
    pub const fn new(commands: Vec<Command>) -> Self {
        Self { commands }
    }

    /// Returns every leaf, in the order of the tree.
    #[must_use]
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// Returns the leaf at `path`, or `None` when no leaf has it.
    #[must_use]
    pub fn command(&self, path: &str) -> Option<&Command> {
        self.commands
            .iter()
            .find(|command| command.leaf.path == path)
    }

    /// Returns how many words the longest path of the tree has, and one for a tree with no leaf.
    #[must_use]
    pub fn longest(&self) -> usize {
        self.commands
            .iter()
            .map(|command| command.leaf.path.split(' ').count())
            .max()
            .unwrap_or(1)
    }
}
