// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trait of an engine: one method for each question, answered in the engine's own words.

use super::asked::{Asked, Unanswered};
use crate::profile::Profile;

/// Answers the questions of a run, each in the engine's own words.
///
/// A face never calls an engine: it holds one, and hands it to the
/// function of its question, [`profile`](crate::profile()) today, which
/// spells the answer.
pub trait Engine: Send + Sync {
    /// Returns the profile of the graph that `asked` names.
    ///
    /// # Errors
    ///
    /// [`Unanswered::NoSuchFolder`], when the folder asked of is not
    /// there, or is no folder; [`Unanswered::NoRepository`], when it is in
    /// no repository; [`Unanswered::InsideRepository`], when it lies inside
    /// one and is not its top; [`Unanswered::BareRepository`], when it is,
    /// or lies inside, a repository with no working tree;
    /// [`Unanswered::Unreadable`], when it, or what it holds, cannot be
    /// read; [`Unanswered::UnknownRoot`], when a root that a project's file
    /// states holds no file of the codebase;
    /// [`Unanswered::UnreadableProject`], when a project's file cannot be
    /// read; and [`Unanswered::Unbuilt`], when no graph is built of what
    /// was read, a fault of the engine's own.
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered>;
}
