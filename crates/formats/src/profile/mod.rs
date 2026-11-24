// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile: what `profile` returns of a codebase's graph, as the page `docs/spec/profile.md` states it.
//!
//! [`result`] holds the profile and its parts, [`listed`] the files that a
//! part names, no more than a bound of them, [`read`] how a profile is
//! read, and [`schema`] its committed schema.

mod listed;
mod read;
mod result;
mod schema;

#[cfg(test)]
mod tests;

pub use listed::{LISTED, Listed};
pub use read::ProfileError;
pub use result::{Cycles, Files, LeftOut, PROFILE_VERSION, Profile, Revision, Unread, WHEN};
pub use schema::{PROFILE_SCHEMA, profile_schema};
