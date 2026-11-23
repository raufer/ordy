// SPDX-License-Identifier: MIT OR Apache-2.0
//! What makes no graph: why a builder's content was not frozen.

use std::fmt;

/// What makes no graph.
///
/// A freeze looks for each alternative in the order below, and gives the
/// first that it finds, with the path, the name or the pair of them that
/// comes first in order. So the same content is refused in the same way
/// whatever order it was given in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BuildError {
    /// A file is given as a source file and as a test file.
    Kinds {
        /// The file's path.
        path: String,
    },
    /// An edge goes from or to a path that is no file of the graph.
    Edge {
        /// The path.
        path: String,
    },
    /// Two units have one name.
    Named {
        /// The name.
        unit: String,
    },
    /// A unit holds a path that is no file of the graph.
    Unit {
        /// The unit's name.
        unit: String,
        /// The path.
        path: String,
    },
    /// A file is in two units.
    Shared {
        /// The file's path.
        path: String,
        /// The first of the two units, in the order of their names.
        unit: String,
        /// The second.
        other: String,
    },
    /// A module name is given to a path that is no file of the graph.
    Module {
        /// The path.
        path: String,
    },
    /// A file is given a module name that is empty, or that has an empty
    /// part: one that opens or ends with a dot, or holds two dots in a row.
    EmptyPart {
        /// The file's path.
        path: String,
        /// The module name.
        module: String,
    },
    /// A file is given two module names.
    Modules {
        /// The file's path.
        path: String,
    },
    /// Two files are given one module name.
    Ambiguous {
        /// The module name.
        module: String,
    },
    /// More was given than a snapshot counts: more labels than 65,536, or
    /// files, edges or texts past what a number of 4 bytes counts. Where
    /// the paths or the labels given are themselves past that count, what
    /// came after was not kept, and this is found before every other.
    TooLarge,
}

impl fmt::Display for BuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kinds { path } => write!(
                formatter,
                "The file `{path}` is given as a source file and as a test file. Give each file one kind."
            ),
            Self::Edge { path } => write!(
                formatter,
                "An edge goes from or to `{path}`, which is no file of the graph. Give the file, or leave the edge out."
            ),
            Self::Named { unit } => write!(
                formatter,
                "Two units are named `{unit}`. Give each unit a name of its own."
            ),
            Self::Unit { unit, path } => write!(
                formatter,
                "The unit `{unit}` holds `{path}`, which is no file of the graph. Give the file, or leave it out of the unit."
            ),
            Self::Shared { path, unit, other } => write!(
                formatter,
                "The file `{path}` is in the units `{unit}` and `{other}`. Keep each file in one unit at most."
            ),
            Self::Module { path } => write!(
                formatter,
                "A module name is given to `{path}`, which is no file of the graph. Give the file, or leave its module name out."
            ),
            Self::EmptyPart { path, module } => write!(
                formatter,
                "The file `{path}` is given the module name `{module}`, which is empty or has an empty part. Give it a name of one or more parts joined by dots, none of them empty."
            ),
            Self::Modules { path } => write!(
                formatter,
                "The file `{path}` is given two module names. Give each file one module name at most."
            ),
            Self::Ambiguous { module } => write!(
                formatter,
                "Two files are given the module name `{module}`. Give each module name to one file."
            ),
            Self::TooLarge => write!(
                formatter,
                "The graph holds more files, edges, labels or text than a snapshot counts. Freeze a part of the codebase."
            ),
        }
    }
}

impl std::error::Error for BuildError {}
