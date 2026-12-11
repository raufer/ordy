// SPDX-License-Identifier: MIT OR Apache-2.0
//! The base that a change is measured against, and why a change has no head or no base, in the engine's own words (section 2 of `docs/spec/check.md`).

use ports::TreeError;

use crate::question::{Unanswered, unanswered};

/// Which revision of a change a refusal of a revision is of: the one that
/// `--at` names, or would, and the one that `--base` names, or would.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The head.
    Head,
    /// The base.
    Base,
}

/// The base that a head is compared with (2.3 to 2.8 of
/// `docs/spec/check.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaseAsked {
    /// The revision whose merge bases with the head are the base, as it
    /// was given, or as the history shows its remote's default branch.
    pub asked: String,
    /// Whether it is the remote's default branch, no base having been
    /// named.
    pub default: bool,
    /// The id of each merge base, in the order of the ids: one at least.
    pub commits: Vec<String>,
    /// Whether the history is cut, as a shallow clone's is.
    pub shallow: bool,
}

/// Why a change has no head or no base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unresolved {
    /// The folder is refused as `profile` refuses it, or a revision of
    /// `side` as `profile --at` refuses one.
    Unanswered {
        /// Why.
        unanswered: Unanswered,
        /// Which revision a refusal of a revision is of.
        side: Side,
    },
    /// No base was named, and the history records no default branch for
    /// its remote.
    NoDefaultBase {
        /// The folder asked of.
        folder: String,
        /// The remote.
        remote: String,
        /// The branches of the remote named `main`, `master` or `dev` that
        /// the history holds, as git shows them.
        branches: Vec<String>,
    },
    /// The base and the head share no commit, in a history that is whole.
    NoMergeBase {
        /// The folder asked of.
        folder: String,
        /// The base asked.
        revision: String,
    },
}

impl Unresolved {
    /// Returns the refusal of a folder or a revision of `side`.
    pub(crate) const fn of(unanswered: Unanswered, side: Side) -> Self {
        Self::Unanswered { unanswered, side }
    }
}

/// Returns the refusal, of a revision of `side` where it is one, that the
/// tree's refusal of the folder `folder` gives.
pub(crate) fn refused(folder: &str, side: Side) -> impl Fn(TreeError) -> Unresolved + '_ {
    move |error| Unresolved::of(unanswered(folder, error), side)
}

/// Returns the refusal of a revision of `side` where an [`Unanswered`] is
/// one.
pub(crate) const fn unbuilt(side: Side) -> impl Fn(Unanswered) -> Unresolved {
    move |unanswered| Unresolved::of(unanswered, side)
}
