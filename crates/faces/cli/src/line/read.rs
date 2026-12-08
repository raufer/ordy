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

/// A command line that names a leaf and gives only options that every command or that leaf takes.
#[derive(Clone, Debug)]
pub(crate) struct Line<'t> {
    /// The leaf that the command line names, or the one that describes the tree when it names none.
    pub(crate) command: &'t Command,
    /// Whether the command line's own words name the leaf.
    pub(crate) named: bool,
    /// The leaf's own words: the positional words after its path.
    pub(crate) words: Vec<String>,
    /// The leaf's own options, each with its value, in their order.
    pub(crate) options: Vec<(String, String)>,
    /// The refusal of the first of the leaf's own options that is given
    /// twice or with no value, which comes after the setting's (5.3 of
    /// `docs/spec/output.md`).
    pub(crate) misused: Option<Refusal>,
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

/// An option as the command line gives it: its name, and its value where
/// it is given one.
struct Given<'w> {
    /// The word that gives it, whole.
    word: &'w str,
    /// Its name: the word, or what stands before its `=`.
    name: &'w str,
    /// Its value: the text after its `=`, or the word after it.
    value: Option<&'w str>,
}

/// Returns the options and the positional words of `words`: a word that is
/// an option is one, with the text after its `=` as its value; one that a
/// leaf of `tree` takes with a value, and that has no `=`, takes the word
/// after it as its value, unless that word begins with `-`.
fn parted<'w>(tree: &Tree, words: &'w [String]) -> (Vec<Given<'w>>, Vec<&'w String>) {
    let taken: Vec<&str> = tree
        .commands()
        .iter()
        .flat_map(|command| command.takes().iter().copied())
        .collect();
    let mut given = words.iter().filter(|word| !word.is_empty());
    let (mut options, mut positional) = (Vec::new(), Vec::new());
    while let Some(word) = given.next() {
        if !is_option(word) {
            positional.push(word);
            continue;
        }
        let (name, value) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None if taken.contains(&word.as_str()) => {
                let next = given.clone().next().filter(|next| !next.starts_with('-'));
                (
                    word.as_str(),
                    next.and_then(|_| given.next().map(String::as_str)),
                )
            }
            None => (word.as_str(), None),
        };
        options.push(Given { word, name, value });
    }
    (options, positional)
}

/// Returns the refusal of the first of `options` that `command` takes as
/// its own and that is given twice, or with no value, in their order: an
/// option whose `=` is followed by nothing, such as `--to=`, has none, and
/// a switch is given with none.
fn misused(command: &Command, options: &[Given<'_>]) -> Option<Refusal> {
    let mut seen: Vec<&str> = Vec::new();
    for option in options {
        if command.switches().contains(&option.word) {
            if seen.contains(&option.word) {
                return Some(Refusal::invalid_option_use(option.word, "twice"));
            }
            seen.push(option.word);
            continue;
        }
        if !command.takes().contains(&option.name) {
            continue;
        }
        if option.value.is_none_or(str::is_empty) {
            return Some(Refusal::invalid_option_use(option.name, "no_value"));
        }
        if seen.contains(&option.name) {
            return Some(Refusal::invalid_option_use(option.name, "twice"));
        }
        seen.push(option.name);
    }
    None
}

/// Reads `words`, the command line after the program's name, against `tree`.
///
/// An empty word is ignored. A command line is refused `unknown_command` when its
/// first positional words spell no path, and else `unknown_option` when it
/// gives an option that neither every command nor its leaf takes; one of
/// the leaf's own options given twice or with no value, or a switch given
/// twice, is carried to be refused `invalid_option_use` after the setting
/// is read. A switch is given as its word alone: given a value, it is an
/// option that the leaf does not take. With no
/// positional word the command line
/// calls the leaf that describes the tree, or is refused `unknown_command`
/// on a tree that has no such leaf.
pub(crate) fn read<'t>(tree: &'t Tree, words: &[String]) -> Read<'t> {
    let (options, positional) = parted(tree, words);
    let human = options.iter().any(|option| option.word == HUMAN);
    let asks = if options.iter().any(|option| option.word == VERSION) {
        Asks::Version
    } else if options.iter().any(|option| option.word == HELP) {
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
    let unknown = options.iter().find(|option| {
        OPTIONS.iter().all(|(name, _)| *name != option.word)
            && !command.takes().contains(&option.name)
            && !command.switches().contains(&option.word)
    });
    if let Some(option) = unknown {
        let refusal = Refusal::unknown_option(&echo(option.word));
        return Read::Refused {
            command: format!("{PROGRAM} {path}"),
            refusal,
            next_actions: vec![Tree::describing(path), Tree::listing()],
            human,
        };
    }
    Read::Call(Line {
        command,
        named: count > 0,
        words: positional.into_iter().skip(count).cloned().collect(),
        options: options
            .iter()
            .filter_map(|option| {
                if command.switches().contains(&option.word) {
                    return Some((option.word.to_owned(), String::new()));
                }
                option
                    .value
                    .map(|value| (option.name.to_owned(), value.to_owned()))
                    .filter(|_| command.takes().contains(&option.name))
            })
            .collect(),
        misused: misused(command, &options),
        human,
        asks,
    })
}
