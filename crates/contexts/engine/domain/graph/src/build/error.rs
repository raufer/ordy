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
    /// A dotted name, given as a file's module name or as a name that
    /// gives something, is empty or has an empty part: it opens or ends
    /// with a dot, or holds two dots in a row.
    EmptyPart {
        /// The dotted name.
        module: String,
    },
    /// A file is given two module names.
    Modules {
        /// The file's path.
        path: String,
    },
    /// A dotted name is said to give a path that is no file of the graph.
    Gives {
        /// The dotted name.
        module: String,
        /// The path.
        path: String,
    },
    /// A dotted name is said to give two things: two files, as where two
    /// files are given one module name, or a file and a package with no
    /// file.
    TwiceGiven {
        /// The dotted name.
        module: String,
    },
    /// A dotted name of more than one part gives something, and its
    /// parent, the name less its last part, gives nothing: a statement
    /// that names the parent would name nothing, and one that names the
    /// name a file.
    Unparented {
        /// The dotted name.
        module: String,
    },
    /// An edge into an external package goes from a path that is no file
    /// of the graph.
    External {
        /// The path.
        path: String,
    },
    /// An external package is named by what is no import root: the empty
    /// text, a text with a dot, or a dotted name that gives something.
    ImportRoot {
        /// The text given as the import root.
        package: String,
    },
    /// A missing import is given for a path that is no file of the graph.
    Missing {
        /// The path.
        path: String,
    },
    /// A missing import's name is none: after its leading dots it has an
    /// empty part; or it is written from the top and is empty, gives
    /// something, or has a first part that gives nothing, which makes it
    /// the name of an external package.
    MissingName {
        /// The path of the file whose missing import it is.
        path: String,
        /// The name.
        name: String,
    },
    /// More was given than a snapshot counts: more labels, or more
    /// external packages, than 65,536, or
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
            Self::EmptyPart { module } => write!(
                formatter,
                "The dotted name `{module}` is empty or has an empty part. Give a name of one or more parts joined by dots, none of them empty."
            ),
            Self::Modules { path } => write!(
                formatter,
                "The file `{path}` is given two module names. Give each file one module name at most."
            ),
            Self::Gives { module, path } => write!(
                formatter,
                "The dotted name `{module}` is said to give `{path}`, which is no file of the graph. Give the file, or leave out what the name gives."
            ),
            Self::TwiceGiven { module } => write!(
                formatter,
                "The dotted name `{module}` is said to give two things. Say once what each dotted name gives: one file, or a package with no file."
            ),
            Self::Unparented { module } => write!(
                formatter,
                "The dotted name `{module}` gives something, and the name less its last part gives nothing. Say what each prefix of a name gives: a file, or a package with no file."
            ),
            Self::External { path } => write!(
                formatter,
                "An edge into an external package goes from `{path}`, which is no file of the graph. Give the file, or leave the edge out."
            ),
            Self::ImportRoot { package } => write!(
                formatter,
                "The external package `{package}` is no import root: it is empty, holds a dot, or is a dotted name that gives something. Name an external package by the first part of a name, where that part gives nothing."
            ),
            Self::Missing { path } => write!(
                formatter,
                "A missing import is given for `{path}`, which is no file of the graph. Give the file, or leave the missing import out."
            ),
            Self::MissingName { path, name } => write!(
                formatter,
                "The missing import `{name}` of `{path}` is no missing import: it has an empty part; or it is written from the top and is empty, gives something, or has a first part that gives nothing. Give the dotted name that was looked up, whose first part gives something, or the name as it is written, with its dots."
            ),
            Self::TooLarge => write!(
                formatter,
                "The graph holds more files, edges, labels, external packages or text than a snapshot counts. Freeze a part of the codebase."
            ),
        }
    }
}

impl std::error::Error for BuildError {}
