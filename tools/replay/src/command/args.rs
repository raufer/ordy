// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command line that the comparer takes.

/// The command line, in one sentence for a person.
pub const USAGE: &str =
    "usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>]";

/// What the command line asks: the file of each side, and the explanations when given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The path of the file of import-linter's verdicts.
    pub oracle: String,
    /// The path of the file of records.
    pub records: String,
    /// The path of the file of explanations, when one is given.
    pub explained: Option<String>,
}

/// Returns what `words`, the words after the program's name, ask, or `None` for a command line that the comparer does not take.
#[must_use]
pub fn parse(words: &[String]) -> Option<Asked> {
    match words {
        [command, oracle, records] if command == "verdicts" => Some(Asked {
            oracle: oracle.clone(),
            records: records.clone(),
            explained: None,
        }),
        [command, oracle, records, flag, explained]
            if command == "verdicts" && flag == "--explained" =>
        {
            Some(Asked {
                oracle: oracle.clone(),
                records: records.clone(),
                explained: Some(explained.clone()),
            })
        }
        _ => None,
    }
}
