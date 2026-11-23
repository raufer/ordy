// SPDX-License-Identifier: MIT OR Apache-2.0
//! An edge and its manner, which is its certainty, its hop word and its mechanism, and the number that a snapshot keeps a manner in.

use crate::id::{FileId, MechanismId, Role};

/// Says how sure the graph is of an edge: surely there, or perhaps there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Certainty {
    /// The edge is surely there.
    Certain,
    /// The edge may be there.
    Possible,
}

/// Says when an edge's target loads, by its hop word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Loads {
    /// At import.
    AtImport,
    /// Later.
    Later,
    /// For types only.
    ForTypes,
}

impl Loads {
    /// Returns the byte that a snapshot keeps the hop word in: 0 for at
    /// import, 1 for later, 2 for types only.
    pub(crate) const fn byte(self) -> u8 {
        match self {
            Self::AtImport => 0,
            Self::Later => 1,
            Self::ForTypes => 2,
        }
    }

    /// Returns the hop word that `byte` keeps; none for any other byte.
    pub(crate) const fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::AtImport),
            1 => Some(Self::Later),
            2 => Some(Self::ForTypes),
            _ => None,
        }
    }
}

/// An edge of the graph of the role `R`: the file `from` can load the file
/// `to`.
///
/// Two edges compare in the order of their fields below, which is the
/// order in which a graph gives them: by the file that they go from, the
/// file that they go to, their mechanism, their hop word, and last their
/// certainty. So the edges that go from one file, and those that go to
/// one file, arrive rising.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Edge<R: Role> {
    /// The file that can load.
    pub from: FileId<R>,
    /// The file that it can load.
    pub to: FileId<R>,
    /// How the edge is known: the id of its label.
    pub mechanism: MechanismId<R>,
    /// When `to` loads, by its hop word.
    pub loads: Loads,
    /// How sure the graph is of the edge.
    pub certainty: Certainty,
}

/// The manner of an edge: how sure the graph is of it, when its target
/// loads, and by what mechanism it is known. A snapshot keeps it in one
/// number of four bytes: the certainty, the hop word, then the mechanism in
/// two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Manner {
    /// How sure the graph is of the edge.
    pub(crate) certainty: Certainty,
    /// When the edge's target loads.
    pub(crate) loads: Loads,
    /// The place of the mechanism's label among the graph's labels.
    pub(crate) mechanism: u16,
}

impl Manner {
    /// Returns the number that keeps the manner: its lowest byte 0 for
    /// certain and 1 for possible; the next 0 for at import, 1 for later and
    /// 2 for types only; its two highest the mechanism. So two numbers
    /// compare by their mechanism, then their hop word, then their
    /// certainty.
    pub(crate) const fn word(self) -> u32 {
        let certainty = match self.certainty {
            Certainty::Certain => 0,
            Certainty::Possible => 1,
        };
        let [low, high] = self.mechanism.to_le_bytes();
        u32::from_le_bytes([certainty, self.loads.byte(), low, high])
    }

    /// Returns the manner that `word` keeps; none where its certainty or its
    /// hop word is a byte that keeps neither.
    pub(crate) const fn of(word: u32) -> Option<Self> {
        let [certainty, loads, low, high] = word.to_le_bytes();
        let certainty = match certainty {
            0 => Certainty::Certain,
            1 => Certainty::Possible,
            _ => return None,
        };
        let Some(loads) = Loads::of(loads) else {
            return None;
        };
        Some(Self {
            certainty,
            loads,
            mechanism: u16::from_le_bytes([low, high]),
        })
    }
}

/// Returns what tells one edge between two files from another: the
/// mechanism and the hop word of `word`, and not its certainty, since an
/// edge given as certain and as possible is one edge.
pub(crate) const fn identity(word: u32) -> u32 {
    word >> 8
}
