// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command line that the comparer takes.

/// The command line, in one sentence for a person.
pub const USAGE: &str =
    "usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>]";

/// The files of a comparison: the file of each side, and the explanations when given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The path of the file of import-linter's verdicts.
    pub oracle: String,
    /// The path of the file of records.
    pub records: String,
    /// The path of the file of explanations, when one is given.
    pub explained: Option<String>,
}

/// What the command line asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// The usage: a word of the command line is `--help` or `-h`.
    Usage,
    /// A comparison of import-linter's verdicts with records.
    Verdicts(Files),
}

/// Returns what `words`, the words after the program's name, ask, or `None` for a command line that the comparer does not take.
///
/// `--help` or `-h`, anywhere on the command line, asks for the usage and
/// nothing else.
#[must_use]
pub fn parse(words: &[String]) -> Option<Asked> {
    if words.iter().any(|word| word == "--help" || word == "-h") {
        return Some(Asked::Usage);
    }
    match words {
        [command, oracle, records] if command == "verdicts" => Some(Asked::Verdicts(Files {
            oracle: oracle.clone(),
            records: records.clone(),
            explained: None,
        })),
        [command, oracle, records, flag, explained]
            if command == "verdicts" && flag == "--explained" =>
        {
            Some(Asked::Verdicts(Files {
                oracle: oracle.clone(),
                records: records.clone(),
                explained: Some(explained.clone()),
            }))
        }
        _ => None,
    }
}
