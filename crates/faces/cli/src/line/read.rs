// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a command line: the words after the program's name, read against the tree.

use formats::{NextAction, PROGRAM, Refusal};

use crate::line::echo;
use crate::{Command, DESCRIBE, HELP, HUMAN, OPTIONS, Tree, VERSION};

/// What a command line asks of the leaf that it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asks {
    /// The leaf's run.
    Run,
    /// The leaf's description in place of its run: `--help`.
    Help,
    /// The program's version in place of any run: `--version`, which is read before `--help`.
    Version,
}

/// A command line that names a leaf and gives only options that every command takes.
#[derive(Clone, Debug)]
pub(crate) struct Line<'t> {
    /// The leaf that the command line names, or the one that describes the tree when it names none.
    pub(crate) command: &'t Command,
    /// Whether the command line's own words name the leaf.
    pub(crate) named: bool,
    /// The leaf's own words: the positional words after its path.
    pub(crate) words: Vec<String>,
    /// Whether the command line asks for the rendering for a person.
    pub(crate) human: bool,
    /// What the command line asks of the leaf.
    pub(crate) asks: Asks,
}

/// What reading a command line gives: a call of a leaf, or the refusal of the command line.
#[derive(Clone, Debug)]
pub(crate) enum Read<'t> {
    /// The command line calls a leaf.
    Call(Line<'t>),
    /// The command line is refused before any leaf reads its words.
    Refused {
        /// The `command` of the output: the program's name and the path or the words that were read as one.
        command: String,
        /// Why the command line is refused.
        refusal: Refusal,
        /// The commands that may follow.
        next_actions: Vec<NextAction>,
        /// Whether the command line asks for the rendering for a person.
        human: bool,
    },
}

/// Returns whether `word` is an option: it begins with `-` and is longer than that one character.
fn is_option(word: &str) -> bool {
    word.starts_with('-') && word.chars().nth(1).is_some()
}

/// Returns the leaf that the longest path spelt by the first of `positional` names, with how many words its path has.
fn named<'t>(tree: &'t Tree, positional: &[&String]) -> Option<(&'t Command, usize)> {
    (1..=tree.longest().min(positional.len()))
        .rev()
        .find_map(|count| {
            let path: Vec<&str> = positional
                .iter()
                .take(count)
                .map(|word| word.as_str())
                .collect();
            tree.command(&path.join(" "))
                .map(|command| (command, count))
        })
}

/// Returns the path of the leaf that the positional words of `words` name, as [`read`] finds it; none where there is no positional word, or where they spell no path.
pub(crate) fn named_path<'t>(tree: &'t Tree, words: &[String]) -> Option<&'t str> {
    let positional: Vec<&String> = words
        .iter()
        .filter(|word| !word.is_empty() && !is_option(word))
        .collect();
    named(tree, &positional).map(|(command, _)| command.leaf().path.as_str())
}

/// Reads `words`, the command line after the program's name, against `tree`.
///
/// An empty word is ignored. A command line is refused `unknown_command` when its
/// first positional words spell no path, and else `unknown_option` when it
/// gives an option that no command takes. With no positional word the command line
/// calls the leaf that describes the tree, or is refused `unknown_command`
/// on a tree that has no such leaf.
pub(crate) fn read<'t>(tree: &'t Tree, words: &[String]) -> Read<'t> {
    let given: Vec<&String> = words.iter().filter(|word| !word.is_empty()).collect();
    let (options, positional): (Vec<&String>, Vec<&String>) =
        given.into_iter().partition(|word| is_option(word));
    let human = options.iter().any(|option| *option == HUMAN);
    let asks = if options.iter().any(|option| *option == VERSION) {
        Asks::Version
    } else if options.iter().any(|option| *option == HELP) {
        Asks::Help
    } else {
        Asks::Run
    };
    let found = if positional.is_empty() {
        tree.command(DESCRIBE).map(|command| (command, 0))
    } else {
        named(tree, &positional)
    };
    let Some((command, count)) = found else {
        let called: Vec<&str> = positional
            .iter()
            .take(tree.longest())
            .map(|word| word.as_str())
            .collect();
        let called = echo(&called.join(" "));
        let command = if called.is_empty() {
            PROGRAM.to_owned()
        } else {
            format!("{PROGRAM} {called}")
        };
        return Read::Refused {
            command,
            refusal: Refusal::unknown_command(&called),
            next_actions: tree.near(&called),
            human,
        };
    };
    let path = command.leaf().path.as_str();
    let unknown = options
        .iter()
        .find(|option| OPTIONS.iter().all(|(name, _)| *name != option.as_str()));
    if let Some(option) = unknown {
        return Read::Refused {
            command: format!("{PROGRAM} {path}"),
            refusal: Refusal::unknown_option(&echo(option)),
            next_actions: vec![Tree::describing(path), Tree::listing()],
            human,
        };
    }
    Read::Call(Line {
        command,
        named: count > 0,
        words: positional.into_iter().skip(count).cloned().collect(),
        human,
        asks,
    })
}
