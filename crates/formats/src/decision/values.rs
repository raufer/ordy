// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two closed sets of reasons that a decision's record gives: why a change owes a test file, and why a decision could not be narrowed.

/// Why a change owes a test file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TestedBy {
    /// The change touches the test file itself.
    Changed,
    /// The test file may reach a changed file.
    Reached,
    /// A recording says that the test read a changed path.
    Recorded,
    /// A stage of policy added it.
    Stage,
}

impl TestedBy {
    /// Every reason that a change owes a test file, in the order of the page.
    pub const ALL: [Self; 4] = [Self::Changed, Self::Reached, Self::Recorded, Self::Stage];

    /// Returns the reason's word, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Changed => "changed",
            Self::Reached => "reached",
            Self::Recorded => "recorded",
            Self::Stage => "stage",
        }
    }

    /// Returns the reason that `name` spells, or `None` for a word that is no such reason.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|by| by.name() == name)
    }
}

/// Why a decision could not be narrowed, and owes every test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnnarrowedBy {
    /// A changed path that every test may depend on.
    Input,
    /// A changed file could not be read.
    Unparsed,
    /// A changed path that no edge, recording or stage explains.
    Unread,
    /// A recording says that every test read a changed path.
    Recorded,
    /// A stage of policy widened the decision to everything.
    Stage,
    /// The narrowed decision would pass the share of tests that policy allows.
    Cap,
    /// No fresh recording was given.
    Unrecorded,
    /// The caller asked for everything.
    Asked,
}

impl UnnarrowedBy {
    /// Every reason that a decision could not be narrowed, in the order of the page.
    pub const ALL: [Self; 8] = [
        Self::Input,
        Self::Unparsed,
        Self::Unread,
        Self::Recorded,
        Self::Stage,
        Self::Cap,
        Self::Unrecorded,
        Self::Asked,
    ];

    /// Returns the reason's word, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Unparsed => "unparsed",
            Self::Unread => "unread",
            Self::Recorded => "recorded",
            Self::Stage => "stage",
            Self::Cap => "cap",
            Self::Unrecorded => "unrecorded",
            Self::Asked => "asked",
        }
    }

    /// Returns the reason that `name` spells, or `None` for a word that is no such reason.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|by| by.name() == name)
    }
}
