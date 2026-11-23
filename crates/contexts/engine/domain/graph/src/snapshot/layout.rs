// SPDX-License-Identifier: MIT OR Apache-2.0
//! The layout of a snapshot: a header of 28 bytes, a table of 20 entries, then the 20 sections, one after the other in the table's order.
//!
//! The header is the signature, 12 bytes; the version, its major and then
//! its minor, a number of 4 bytes each; and the seal, 8 bytes. An entry of the table is two numbers of 8
//! bytes: where its section starts, counted from the first byte of the
//! snapshot, and how many bytes it holds. Every number is little-endian.
//! The first section starts where the table ends, each next one where the
//! one before it ends, and the last ends where the bytes of minor 0 end:
//! what a later minor appends follows it. The sections of numbers of 4
//! bytes come first, then the sections of bytes, so that every number
//! stands at a multiple of 4 from the snapshot's start.

/// The signature that every snapshot opens with: 12 bytes of ASCII.
pub(crate) const SIGNATURE: [u8; 12] = *b"frozen graph";

/// Names a version of the layout by its major and its minor.
///
/// A minor appends bytes after the last section of the minor before it,
/// and changes nothing that an earlier minor wrote, so that a reader of an
/// earlier minor reads a later one whole and ignores what it appends. Any
/// other change, a section added among the 20 or a number of another
/// width among them, is a new major, which a reader of another major
/// refuses. A snapshot is kept to save a freeze, so a new major costs one
/// freeze of each graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// The major: a reader reads its own alone.
    pub major: u32,
    /// The minor: a reader reads every minor of its major.
    pub minor: u32,
}

/// The version that this crate writes, and the major that it reads: 1.0.
pub const VERSION: Version = Version { major: 1, minor: 0 };

/// Where the major stands: after the signature.
pub(crate) const MAJOR_AT: usize = 12;

/// Where the minor stands: after the major.
pub(crate) const MINOR_AT: usize = 16;

/// Where the version ends and the seal starts: the bytes before it are the
/// signature and the version.
pub(crate) const SEALED_FROM: usize = 20;

/// How many bytes the header holds: the signature, the version and the seal.
pub(crate) const HEADER: usize = 28;

/// How many bytes an entry of the table holds: a start and a length.
pub(crate) const ENTRY: usize = 16;

/// How many sections a snapshot holds.
pub(crate) const SECTIONS: usize = 20;

/// Where the table ends and the first section starts.
pub(crate) const TABLE_END: usize = HEADER + SECTIONS * ENTRY;

/// The number that stands for "none" where a section keeps a unit or a
/// module for each file: no list of a snapshot is long enough to hold an
/// item at it.
pub(crate) const NONE: u32 = u32::MAX;

/// Names a section of a snapshot, in the order of the table.
///
/// A section of offsets holds one number more than the items it bounds:
/// item `i` lies between its numbers `i` and `i + 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Section {
    /// For each file in the order of the paths, where its path starts in
    /// [`Section::PathText`], and where the last one ends.
    PathOffsets,
    /// For each file, where its edges start in [`Section::OutTargets`] and
    /// [`Section::OutManners`], and where the last file's end.
    OutOffsets,
    /// For each edge, by its source, its target and its manner in order, the
    /// file that it goes to.
    OutTargets,
    /// For each edge in the order of [`Section::OutTargets`], its manner.
    OutManners,
    /// For each file, where the edges that go to it start in
    /// [`Section::InSources`] and [`Section::InManners`], and where the last
    /// file's end.
    InOffsets,
    /// For each edge, by its target, its source and its manner in order, the
    /// file that it goes from.
    InSources,
    /// For each edge in the order of [`Section::InSources`], its manner.
    InManners,
    /// For each label in order, where it starts in [`Section::LabelText`],
    /// and where the last one ends.
    LabelOffsets,
    /// For each unit in the order of the names, where its name starts in
    /// [`Section::UnitNameText`], and where the last one ends.
    UnitNameOffsets,
    /// For each unit, where its files start in [`Section::UnitFiles`], and
    /// where the last unit's end.
    UnitFileOffsets,
    /// For each unit, its files in order.
    UnitFiles,
    /// For each file, its unit, or the number that stands for none.
    FileUnits,
    /// For each module name in order, where it starts in
    /// [`Section::ModuleNameText`], and where the last one ends.
    ModuleNameOffsets,
    /// For each module name in order, the file that it names.
    ModuleFiles,
    /// For each file, its module name, or the number that stands for none.
    FileModules,
    /// For each file, a byte for its kind.
    Kinds,
    /// The paths, one after the other in order, in UTF-8.
    PathText,
    /// The labels of the mechanisms, one after the other in order, in UTF-8.
    LabelText,
    /// The units' names, one after the other in order, in UTF-8.
    UnitNameText,
    /// The module names, one after the other in order, in UTF-8.
    ModuleNameText,
}

impl Section {
    /// Every section, in the order of the table.
    pub const ALL: [Self; SECTIONS] = [
        Self::PathOffsets,
        Self::OutOffsets,
        Self::OutTargets,
        Self::OutManners,
        Self::InOffsets,
        Self::InSources,
        Self::InManners,
        Self::LabelOffsets,
        Self::UnitNameOffsets,
        Self::UnitFileOffsets,
        Self::UnitFiles,
        Self::FileUnits,
        Self::ModuleNameOffsets,
        Self::ModuleFiles,
        Self::FileModules,
        Self::Kinds,
        Self::PathText,
        Self::LabelText,
        Self::UnitNameText,
        Self::ModuleNameText,
    ];

    /// Returns whether the section holds numbers of 4 bytes, and not bytes.
    pub(crate) const fn holds_numbers(self) -> bool {
        match self {
            Self::PathOffsets
            | Self::OutOffsets
            | Self::OutTargets
            | Self::OutManners
            | Self::InOffsets
            | Self::InSources
            | Self::InManners
            | Self::LabelOffsets
            | Self::UnitNameOffsets
            | Self::UnitFileOffsets
            | Self::UnitFiles
            | Self::FileUnits
            | Self::ModuleNameOffsets
            | Self::ModuleFiles
            | Self::FileModules => true,
            Self::Kinds
            | Self::PathText
            | Self::LabelText
            | Self::UnitNameText
            | Self::ModuleNameText => false,
        }
    }
}

/// Where a section lies in the bytes of a snapshot: from `start` up to, and
/// not including, `end`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Span {
    /// The first byte of the section.
    pub(crate) start: usize,
    /// The byte after its last.
    pub(crate) end: usize,
}

/// Where each section of one snapshot lies: the sections stand one after
/// the other in the order of the table, so 21 places bound the 20 of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Layout {
    /// Where the first section starts, then where each section ends.
    bounds: [usize; SECTIONS + 1],
}

impl Layout {
    /// Returns the layout of sections that lie between `bounds`: the first
    /// from the first place to the second, and each next one from where the
    /// one before it ends.
    pub(crate) const fn new(bounds: [usize; SECTIONS + 1]) -> Self {
        Self { bounds }
    }

    /// Returns where `section` lies: between the two places at its place
    /// in the table, which is its place among the alternatives of
    /// [`Section`].
    pub(crate) fn span(&self, section: Section) -> Span {
        let at = section as usize;
        match (self.bounds.get(at), self.bounds.get(at + 1)) {
            (Some(start), Some(end)) => Span {
                start: *start,
                end: *end,
            },
            _ => Span::default(),
        }
    }
}
