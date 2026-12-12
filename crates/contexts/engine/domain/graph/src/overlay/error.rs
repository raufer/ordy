// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why an overlay writes no snapshot.

use std::fmt;

/// Why an overlay writes no snapshot of the graph that it assumes.
///
/// A path that is no path of a file is refused as it is said. Where the
/// overlay is written, the paths that it adds are judged first, in their
/// order, then the cuts, in theirs, then the packages that the edges given
/// go into, in theirs, and the first fault is given; so the same overlay is refused in the same way whatever
/// order it was said in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlayError {
    /// A path said is no path of a file of a codebase.
    NoPath {
        /// The path, as it was said.
        path: String,
    },
    /// A path that the overlay adds and a file of the graph overlaid stand
    /// one inside the other: one is a folder that holds the other.
    Nested {
        /// The path added.
        path: String,
        /// The file that holds it, or that it holds, the first in order.
        other: String,
    },
    /// A cut names a path at which the graph holds no file.
    NoFile {
        /// The path.
        path: String,
    },
    /// An edge given goes into an external package whose name names none,
    /// as a freeze refuses it: one that gives something, or of several
    /// parts whose first gives nothing.
    ImportRoot {
        /// The package's name, as it was given.
        package: String,
    },
    /// The graph that the overlay assumes holds more than a snapshot
    /// counts.
    TooLarge,
}

impl fmt::Display for OverlayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPath { path } => write!(
                formatter,
                "`{}` is no path of a file of a codebase: a path is the names of the folders from the codebase's top down to the file, and the file's own, joined by `/`. Name a file by such a path, with no empty name, no `.` or `..`, and no byte 0.",
                path.escape_debug()
            ),
            Self::Nested { path, other } => write!(
                formatter,
                "The overlay adds `{}`, and `{}` stands inside it or holds it, so that one path would be a file and a folder. Add a file at a path that no file of the graph stands under, and under no file.",
                path.escape_debug(),
                other.escape_debug()
            ),
            Self::NoFile { path } => write!(
                formatter,
                "A cut names `{path}`, where the graph holds no file. Cut an import between two files of the graph."
            ),
            Self::ImportRoot { package } => write!(
                formatter,
                "An edge given goes into the external package `{}`, which names none: it gives something, or it has several parts and its first part gives nothing. Name an external package by the first part of a name, where that part gives nothing.",
                package.escape_debug()
            ),
            Self::TooLarge => write!(
                formatter,
                "The graph that the overlay assumes holds more files, edges, labels or text than a snapshot counts. Assume less, or freeze a part of the codebase."
            ),
        }
    }
}

impl std::error::Error for OverlayError {}
