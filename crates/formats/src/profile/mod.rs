// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile: what `profile` returns of a codebase's graph, as the page `docs/spec/profile.md` states it.
//!
//! [`result`] holds the profile and its parts, [`parts`] its roots and its
//! imports, [`projects`] its list by project, [`held`] what holds across
//! the lists of a part, [`listed`] the files or items that a part names, no
//! more than a bound of them, [`read`] how a profile is read, and
//! [`schema`] its committed schema.

mod held;
mod listed;
mod parts;
mod projects;
mod read;
mod result;
mod schema;

#[cfg(test)]
mod tests;

pub use listed::{Bounded, LISTED, Listed};
pub use parts::{
    DroppedRoot, External, Imports, Missing, Package, PassedOver, RootSource, Roots,
    StandardLibrary, UsedRoot, Why,
};
pub use projects::Project;
pub use read::ProfileError;
pub use result::{
    Cycles, Files, LeftOut, PROFILE_VERSION, Possible, Profile, Revision, Unread, WHEN,
};
pub use schema::{PROFILE_SCHEMA, profile_schema};
