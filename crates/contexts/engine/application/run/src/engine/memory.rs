// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine in memory: what stands for the engine in tests.

use std::collections::BTreeMap;

use super::asked::{Asked, Unanswered};
use super::port::Engine;
use crate::profile::Profile;

/// Holds an engine in memory: what a test states that the engine answers of each folder.
///
/// It answers what it was given and composes nothing: a folder that it was
/// given no answer for is not there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemory {
    answers: BTreeMap<String, Result<Profile, Unanswered>>,
}

impl InMemory {
    /// Returns an engine that holds no folder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            answers: BTreeMap::new(),
        }
    }

    /// Returns the engine with `profile` as the profile of the graph under `folder`, in place of what stood there.
    #[must_use]
    pub fn with_profile(mut self, folder: impl Into<String>, profile: Profile) -> Self {
        self.answers.insert(folder.into(), Ok(profile));
        self
    }

    /// Returns the engine with `unanswered` as why the question of the graph under `folder` has no answer, in place of what stood there.
    #[must_use]
    pub fn with_unanswered(mut self, folder: impl Into<String>, unanswered: Unanswered) -> Self {
        self.answers.insert(folder.into(), Err(unanswered));
        self
    }
}

impl Engine for InMemory {
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered> {
        self.answers
            .get(asked.folder())
            .cloned()
            .unwrap_or_else(|| {
                Err(Unanswered::NoSuchFolder {
                    folder: asked.folder().to_owned(),
                })
            })
    }
}
