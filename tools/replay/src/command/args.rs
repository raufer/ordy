// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command line that the comparer takes.

/// The command line, in one sentence for a person.
pub const USAGE: &str = "usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>] [--root <folder>]...";

/// The files of a comparison: the file of each side, the explanations when given, and the codebase's roots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The path of the file of import-linter's verdicts.
    pub oracle: String,
    /// The path of the file of records.
    pub records: String,
    /// The path of the file of explanations, when one is given.
    pub explained: Option<String>,
    /// Each root of the codebase that `--root` gives, in the order given: the path of a folder from the codebase's top, or `.` for the top. None given stands for the top alone.
    pub roots: Vec<String>,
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
/// nothing else. After `verdicts` and its two files, `--explained` with
/// its file may stand once, and `--root` with its folder any number of
/// times, in any order.
#[must_use]
pub fn parse(words: &[String]) -> Option<Asked> {
    if words.iter().any(|word| word == "--help" || word == "-h") {
        return Some(Asked::Usage);
    }
    let [command, oracle, records, options @ ..] = words else {
        return None;
    };
    if command != "verdicts" {
        return None;
    }
    let mut files = Files {
        oracle: oracle.clone(),
        records: records.clone(),
        explained: None,
        roots: Vec::new(),
    };
    for option in options.chunks(2) {
        match option {
            [flag, file] if flag == "--explained" && files.explained.is_none() => {
                files.explained = Some(file.clone());
            }
            [flag, folder] if flag == "--root" => files.roots.push(folder.clone()),
            _ => return None,
        }
    }
    Some(Asked::Verdicts(files))
}
