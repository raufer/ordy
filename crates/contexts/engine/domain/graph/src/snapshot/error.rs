// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why bytes were not opened as a snapshot.

use std::fmt;

use super::layout::{Section, VERSION};

/// What a section holds that the layout does not admit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fault {
    /// The section's entry of the table names bytes that the snapshot does
    /// not hold.
    OutOfBounds,
    /// The section does not start where the one before it ends, or, for the
    /// first, where the table ends.
    Misplaced,
    /// The section holds numbers of 4 bytes, and its length is no multiple
    /// of 4.
    Ragged,
    /// The section holds another count of items than the sections that it
    /// stands beside.
    Miscounted,
    /// The section's offsets do not start at 0, or fall, or do not end
    /// where the items that they bound end.
    Offsets,
    /// A text of the section is not UTF-8.
    NotUtf8,
    /// Two neighbouring items of the section are not in their order, or
    /// are one item twice; or a dotted name that stands twice gives a
    /// package with no file.
    Unsorted,
    /// A dotted name of the section is empty, or has an empty part: an
    /// external package's name, and a missing import's name after its
    /// leading dots, among them.
    EmptyPart,
    /// A dotted name of the section has more than one part, and the
    /// section does not hold its parent, the name less its last part.
    Unparented,
    /// An external package's name is a dotted name that gives something.
    Given,
    /// The first part of a missing import's name, written from the top,
    /// gives nothing: the name is an external package's; or the first
    /// part of an external package's name of several parts gives nothing.
    Rootless,
    /// A byte of the section stands for no kind, no certainty or no hop
    /// word.
    Unknown,
    /// A number of the section names a file, a mechanism or an external
    /// package that the snapshot does not hold.
    OutOfRange,
    /// A target set holds no file.
    Empty,
    /// A target set holds one file alone, which the edge row into it holds
    /// itself.
    Alone,
    /// One file's edge rows of one mechanism and one hop word hold an edge into
    /// one file twice: in two edge rows, which differ in certainty or in line.
    Twice,
    /// A label is the mechanism of no edge row, a target set is the target set
    /// of no edge row, or no edge goes into an external package.
    Unused,
    /// A file's unit does not list the file, or a file's module name does
    /// not give the file.
    Unpaired,
}

/// Why bytes were not opened as a snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OpenError {
    /// The bytes do not open with the signature of a snapshot.
    Unrecognised,
    /// The bytes open with the signature, and end before they state a
    /// major, or, under this reader's major, a minor.
    Unversioned,
    /// The snapshot states a major that this reader does not read; nothing
    /// after the major was read.
    UnknownMajor {
        /// The major that the snapshot states.
        major: u32,
    },
    /// The bytes do not hold their seal: they end before it, or it is not
    /// the seal of the bytes around it, so they were damaged.
    Corrupt,
    /// The bytes hold their seal, and a section holds what the layout does
    /// not admit: no freeze of this major wrote them.
    Malformed {
        /// The section.
        section: Section,
        /// What it holds.
        fault: Fault,
    },
    /// The snapshot states this reader's minor, or an earlier one, and
    /// bytes follow its last section that the minor does not write.
    Trailing {
        /// The minor that the snapshot states.
        minor: u32,
        /// How many bytes follow the last section.
        bytes: usize,
    },
}

impl fmt::Display for OpenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        const AGAIN: &str = "Freeze the graph again, and keep its bytes in place of these.";
        let major = VERSION.major;
        match self {
            Self::Unrecognised => write!(
                formatter,
                "The bytes do not open with the signature of a snapshot, so they hold no graph. {AGAIN}"
            ),
            Self::Unversioned => write!(
                formatter,
                "The bytes end before they state the layout's version, so they hold no graph. {AGAIN}"
            ),
            Self::UnknownMajor { major: found } => write!(
                formatter,
                "The snapshot is written in major {found} of the layout, and this reader reads major {major} alone. {AGAIN}"
            ),
            Self::Corrupt => write!(
                formatter,
                "The bytes do not hold their seal, so they were damaged. {AGAIN}"
            ),
            Self::Malformed { section, fault } => write!(
                formatter,
                "The bytes hold their seal and are no snapshot of major {major}: the section `{section:?}` is `{fault:?}`. {AGAIN}"
            ),
            Self::Trailing { minor, bytes } => write!(
                formatter,
                "The snapshot is written in version {major}.{minor} of the layout, and {bytes} bytes follow its last section that the minor does not write. {AGAIN}"
            ),
        }
    }
}

impl std::error::Error for OpenError {}
