// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cache on disk of each tree's facts.
//!
//! `folder.rs` finds the cache's folder and names what stands in it,
//! `pack.rs` writes and reads a pack, `handle.rs` holds the caches' types,
//! `written.rs` writes a file whole by renaming it into place, and
//! `prune.rs` removes what no run has kept for a month.

mod folder;
mod handle;
mod pack;
mod prune;
mod written;

#[cfg(test)]
mod tests;

pub use folder::{System, Variables, folder};
pub use handle::{DiskCache, DiskCaches};
