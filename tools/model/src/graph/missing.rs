// SPDX-License-Identifier: MIT OR Apache-2.0
//! A missing import of a file as the graph keeps it, with how it fails (2.27 and 2.60 to 2.62 of `docs/spec/graph.md`).

use super::edges::Loads;
use super::given::File;

/// A missing import of a file (2.27 of `docs/spec/graph.md`): the name that
/// it looks up, its hop word, and how it fails (2.60 to 2.62).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Missing {
    /// The file whose statements write it.
    pub file: File,
    /// The name, as the graph keeps it.
    pub name: String,
    /// The hop word of where its statements stand.
    pub loads: Loads,
    /// Whether each statement that writes it stands in a `try` clause that
    /// catches an import's failure (2.60).
    pub caught: bool,
    /// Whether its missing part is looked up in a module (2.61).
    pub in_a_module: bool,
    /// Whether a file on its way reaches at import one that installs
    /// names (2.62).
    pub installed: bool,
}
