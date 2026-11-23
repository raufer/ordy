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
    profiles: BTreeMap<String, Profile>,
}

impl InMemory {
    /// Returns an engine that holds no folder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            profiles: BTreeMap::new(),
        }
    }

    /// Returns the engine with `profile` as the profile of the graph under `folder`, in place of what stood there.
    #[must_use]
    pub fn with_profile(mut self, folder: impl Into<String>, profile: Profile) -> Self {
        self.profiles.insert(folder.into(), profile);
        self
    }
}

impl Engine for InMemory {
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered> {
        self.profiles
            .get(asked.folder())
            .cloned()
            .ok_or_else(|| Unanswered::NoSuchFolder {
                folder: asked.folder().to_owned(),
            })
    }
}
