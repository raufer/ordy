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
    /// there, or is no folder.
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered>;
}
