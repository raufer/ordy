// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why an overlay writes no snapshot.

use std::fmt;

/// Why an overlay writes no snapshot of the graph that it assumes.
///
/// The cuts are judged first, in their order, and the first that names no
/// file is given; so the same overlay is refused in the same way whatever
/// order it was said in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlayError {
    /// A cut names a path at which the graph holds no file.
    NoFile {
        /// The path.
        path: String,
    },
    /// The graph that the overlay assumes holds more than a snapshot
    /// counts.
    TooLarge,
}

impl fmt::Display for OverlayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFile { path } => write!(
                formatter,
                "A cut names `{path}`, where the graph holds no file. Cut an import between two files of the graph."
            ),
            Self::TooLarge => write!(
                formatter,
                "The graph that the overlay assumes holds more files, edges, labels or text than a snapshot counts. Assume less, or freeze a part of the codebase."
            ),
        }
    }
}

impl std::error::Error for OverlayError {}
