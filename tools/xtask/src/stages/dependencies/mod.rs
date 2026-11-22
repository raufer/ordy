// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage that holds the workspace's dependencies to its policy: [`deny`],
//! cargo-deny's licences, sources and suppliers (`MAP-006`).
//!
//! It places each finding where the change would mend it: on the line of the
//! member's manifest that declares the dependency it is reached through, read
//! as the map lint reads it ([`crate::map::workspace`]).

pub mod deny;
mod manifests;

#[cfg(test)]
mod tests;

pub use manifests::{LOCKFILE, Members, changes_declarations, declares, section};
