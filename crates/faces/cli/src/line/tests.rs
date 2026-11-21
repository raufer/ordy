// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a command line: the leaf it names, its options, its refusals, and how much of the caller's text is carried.

use formats::{NextAction, Reason};

use crate::line::{Asks, ECHO, Read, echo, read};
use crate::tree::stand_in;

/// Returns `line` as the words that a shell would hand over: split at each space.
fn words(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

/// Returns what a command line that calls a leaf gives: the leaf's path, whether the command line named it, its own words, and whether it gave `--human` and `--help`.
fn call(read: &Read<'_>) -> Option<(String, bool, Vec<String>, bool, bool)> {
    match read {
        Read::Call(line) => Some((
            line.command.leaf().path.clone(),
            line.named,
            line.words.clone(),
            line.human,
            line.asks == Asks::Help,
        )),
        Read::Refused { .. } => None,
    }
}

/// Returns what a refused command line gives: its `command`, its reason, the keys and values of its details, and its next commands.
fn refused(read: &Read<'_>) -> Option<(String, Option<Reason>, String, Vec<String>)> {
    match read {
        Read::Refused {
            command,
            refusal,
            next_actions,
            ..
        } => Some((
            command.clone(),
            refusal.known(),
            serde_json::Value::Object(refusal.details().clone()).to_string(),
            next_actions
                .iter()
                .map(|next: &NextAction| next.command.clone())
                .collect(),
        )),
        Read::Call(_) => None,
    }
}

/// The longest path that the first words spell names the leaf, and the words after it are the leaf's own.
///
/// Scenario: on a tree with the leaves `describe`, `graph` and `graph reach`, the command lines `graph reach a b`, `graph a` and `graph` are read.
///
/// Expected behavior:
/// - `graph reach a b` calls `graph reach` with the words `a` and `b`;
/// - `graph a` calls `graph` with the word `a`, and `graph` calls it with none;
/// - each command line named its leaf, and asked for neither option.
#[test]
fn the_longest_path_that_the_first_words_spell_names_the_leaf() {
    let tree = stand_in(&["describe", "graph", "graph reach"]);
    let called = |path: &str, own: &[&str]| {
        Some((path.to_owned(), true, words(&own.join(" ")), false, false))
    };

    assert_eq!(
        call(&read(&tree, &words("graph reach a b"))),
        called("graph reach", &["a", "b"])
    );
    assert_eq!(
        call(&read(&tree, &words("graph a"))),
        called("graph", &["a"])
    );
    assert_eq!(
        call(&read(&tree, &words("graph"))),
        Some(("graph".to_owned(), true, Vec::new(), false, false))
    );
}

/// A command line with no positional word calls the leaf that describes the tree, and did not name it.
///
/// Scenario: on a tree with the leaves `describe` and `graph`, the empty command line, a command line of one empty word, and the command line `--human` are read.
///
/// Expected behavior:
/// - each calls `describe` with no word, and is marked as not naming its leaf;
/// - the empty word is ignored;
/// - `--human` is read as the option, never as a word.
#[test]
fn a_line_with_no_positional_word_calls_the_leaf_that_describes_the_tree() {
    let tree = stand_in(&["describe", "graph"]);
    let bare = |human: bool| Some(("describe".to_owned(), false, Vec::new(), human, false));

    assert_eq!(call(&read(&tree, &[])), bare(false));
    assert_eq!(call(&read(&tree, &[String::new()])), bare(false));
    assert_eq!(call(&read(&tree, &words("--human"))), bare(true));
}

/// The options `--human` and `--help`, which every command takes, are read anywhere on the command line, and are never the leaf's words.
///
/// Scenario: on a tree with the leaves `describe` and `graph`, the command lines `--human graph a --help`, `graph --help a` and `graph - a` are read.
///
/// Expected behavior:
/// - the first calls `graph` with the word `a` and both options;
/// - the second calls it with the word `a` and `--help` alone;
/// - a hyphen alone is a word, not an option.
#[test]
fn the_options_that_every_command_takes_are_read_anywhere_on_the_line() {
    let tree = stand_in(&["describe", "graph"]);
    let called = |own: &str, human: bool, help: bool| {
        Some(("graph".to_owned(), true, words(own), human, help))
    };

    assert_eq!(
        call(&read(&tree, &words("--human graph a --help"))),
        called("a", true, true)
    );
    assert_eq!(
        call(&read(&tree, &words("graph --help a"))),
        called("a", false, true)
    );
    assert_eq!(
        call(&read(&tree, &words("graph - a"))),
        called("- a", false, false)
    );
}

/// `--version` is an option that every command takes, read anywhere on the command line.
///
/// Scenario: on a tree with the leaves `describe` and `graph`, the command lines `--version`, `graph a --version`, `--version graph` and `graph a` are read.
///
/// Expected behavior:
/// - each command line that gives the option calls a leaf and asks for the version: the first the leaf `describe`, the two others `graph`;
/// - the option is never the leaf's word: `graph a --version` gives the word `a` alone;
/// - `graph a`, which does not give it, does not ask for the version.
#[test]
fn version_is_an_option_that_every_command_takes_anywhere_on_the_line() {
    let tree = stand_in(&["describe", "graph"]);
    let asked = |line: &str| match read(&tree, &words(line)) {
        Read::Call(line) => Some((
            line.command.leaf().path.clone(),
            line.words.clone(),
            line.asks == Asks::Version,
        )),
        Read::Refused { .. } => None,
    };

    assert_eq!(
        asked("--version"),
        Some(("describe".to_owned(), Vec::new(), true))
    );
    assert_eq!(
        asked("graph a --version"),
        Some(("graph".to_owned(), words("a"), true))
    );
    assert_eq!(
        asked("--version graph"),
        Some(("graph".to_owned(), Vec::new(), true))
    );
    assert_eq!(
        asked("graph a"),
        Some(("graph".to_owned(), words("a"), false))
    );
}

/// First words that spell no path are refused `unknown_command`, with as many words as the longest path has.
///
/// Scenario: on a tree with the leaves `describe`, `graph` and `graph reach`, whose longest path has two words, the command line `grap reach a` is read; on a tree whose one leaf is `describe`, the command line `nope more`.
///
/// Expected behavior:
/// - the first is refused with `command` `importa grap reach` and `details.command` `grap reach`: two words, not three;
/// - the second with `importa nope` and `nope`: one word;
/// - the next actions describe the nearest leaves, then list the tree, and hold none of the words that were given.
#[test]
fn first_words_that_spell_no_path_are_refused_unknown_command() {
    let two = stand_in(&["describe", "graph", "graph reach"]);
    let one = stand_in(&["describe"]);

    assert_eq!(
        refused(&read(&two, &words("grap reach a"))),
        Some((
            "importa grap reach".to_owned(),
            Some(Reason::UnknownCommand),
            r#"{"command":"grap reach"}"#.to_owned(),
            words("importa describe graph reach,importa describe graph,importa describe describe,importa describe")
                .join(" ")
                .split(',')
                .map(str::to_owned)
                .collect(),
        ))
    );
    assert_eq!(
        refused(&read(&one, &words("nope more"))),
        Some((
            "importa nope".to_owned(),
            Some(Reason::UnknownCommand),
            r#"{"command":"nope"}"#.to_owned(),
            vec![
                "importa describe describe".to_owned(),
                "importa describe".to_owned()
            ],
        ))
    );
}

/// The `command` of a command line that names no leaf holds the words as they were given, white space and all.
///
/// Scenario: on a tree whose one leaf is `describe`, a command line whose one word is `foo` and three spaces, and a command line whose one word is a space, are read; then the empty command line, on a tree that has no leaf to describe it.
///
/// Expected behavior:
/// - the first is refused with `command` `importa foo` and the three spaces, the same word that `details.command` holds;
/// - the second with `command` `importa`, a space, and the word, which is a space;
/// - the third, where no word was read, with `command` `importa` alone, and no space after it.
#[test]
fn the_command_of_a_line_that_names_no_leaf_holds_the_words_as_they_were_given() {
    let tree = stand_in(&["describe"]);
    let told = |read: &Read<'_>| refused(read).map(|(command, _, details, _)| (command, details));

    assert_eq!(
        told(&read(&tree, &["foo   ".to_owned()])),
        Some((
            "importa foo   ".to_owned(),
            r#"{"command":"foo   "}"#.to_owned()
        ))
    );
    assert_eq!(
        told(&read(&tree, &[" ".to_owned()])),
        Some(("importa  ".to_owned(), r#"{"command":" "}"#.to_owned()))
    );
    assert_eq!(
        told(&read(&stand_in(&["graph"]), &[])),
        Some(("importa".to_owned(), r#"{"command":""}"#.to_owned()))
    );
}

/// An option that no command takes is refused `unknown_option`, after the path is found.
///
/// Scenario: on a tree with the leaves `describe` and `graph`, the command lines `graph --nope a`, `--nope`, `graph -h` and `nope --nope` are read.
///
/// Expected behavior:
/// - `graph --nope a` is refused with `command` `importa graph`, the option as it was given, and next actions that describe `graph` and list the tree;
/// - `--nope` alone is refused under `importa describe`, the leaf of a command line that names none;
/// - a short option is an option too, and `-h` is refused;
/// - a command line with an unknown path and an unknown option is refused for the path first.
#[test]
fn an_option_that_no_command_takes_is_refused_unknown_option_after_the_path_is_found() {
    let tree = stand_in(&["describe", "graph"]);
    let next = |path: &str| {
        vec![
            format!("importa describe {path}"),
            "importa describe".to_owned(),
        ]
    };

    assert_eq!(
        refused(&read(&tree, &words("graph --nope a"))),
        Some((
            "importa graph".to_owned(),
            Some(Reason::UnknownOption),
            r#"{"option":"--nope"}"#.to_owned(),
            next("graph"),
        ))
    );
    assert_eq!(
        refused(&read(&tree, &words("--nope"))),
        Some((
            "importa describe".to_owned(),
            Some(Reason::UnknownOption),
            r#"{"option":"--nope"}"#.to_owned(),
            next("describe"),
        ))
    );
    assert_eq!(
        refused(&read(&tree, &words("graph -h"))).map(|(_, reason, details, _)| (reason, details)),
        Some((Some(Reason::UnknownOption), r#"{"option":"-h"}"#.to_owned()))
    );
    assert_eq!(
        refused(&read(&tree, &words("nope --nope"))).and_then(|(_, reason, _, _)| reason),
        Some(Reason::UnknownCommand)
    );
}

/// A refused command line keeps the option that asks for the rendering.
///
/// Scenario: on a tree whose one leaf is `describe`, the command lines `nope --human` and `nope` are read.
///
/// Expected behavior:
/// - both are refused, the first marked as asking for the rendering and the second not.
#[test]
fn a_refused_line_keeps_the_option_that_asks_for_the_rendering() {
    let tree = stand_in(&["describe"]);
    let human = |line: &str| match read(&tree, &words(line)) {
        Read::Refused { human, .. } => Some(human),
        Read::Call(_) => None,
    };

    assert_eq!(human("nope --human"), Some(true));
    assert_eq!(human("nope"), Some(false));
}

/// A text that the caller gave is carried no longer than its first 128 characters, and a cut text ends with `…`.
///
/// Scenario: texts of 128 and of 129 characters, of letters with accents so that a character is more than one byte, are carried; then a command line whose first word has 300 characters, and a command line whose option has 300, are read on a tree whose one leaf is `describe`.
///
/// Expected behavior:
/// - the text of 128 characters is carried whole;
/// - the text of 129 is carried as its first 128 characters and `…`;
/// - the refusal of the long word holds 128 of its characters and `…` in `details.command`, and its `command` is `importa `, those characters and `…`;
/// - the refusal of the long option holds its first 128 characters, the two hyphens among them, and `…` in `details.option`.
#[test]
fn a_text_that_the_caller_gave_is_carried_no_longer_than_128_characters() {
    assert_eq!(ECHO, 128);
    let whole = "é".repeat(128);
    assert_eq!(echo(&whole), whole);
    assert_eq!(echo(&"é".repeat(129)), format!("{whole}…"));

    let tree = stand_in(&["describe"]);
    let cut = format!("{}…", "a".repeat(128));
    assert_eq!(
        refused(&read(&tree, &["a".repeat(300)]))
            .map(|(command, _, details, _)| (command, details)),
        Some((
            format!("importa {cut}"),
            format!(r#"{{"command":"{cut}"}}"#)
        ))
    );
    let option = format!("--{}…", "a".repeat(126));
    assert_eq!(
        refused(&read(&tree, &[format!("--{}", "a".repeat(298))]))
            .map(|(_, _, details, _)| details),
        Some(format!(r#"{{"option":"{option}"}}"#))
    );
}
