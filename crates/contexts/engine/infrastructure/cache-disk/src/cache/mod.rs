// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cache on disk of each tree's facts.
//!
//! `folder.rs` finds the cache's folder, holds it to be the user's own and
//! names what stands in it, `pack.rs` writes and reads a pack, `graph.rs`
//! a tree's graph beside it, `handle.rs`
//! holds the caches' types, `opened.rs` opens a file of the cache with
//! care and reads it bounded, `written.rs` writes a file whole by renaming
//! it into place, and `prune.rs` removes what no run has kept for a month,
//! and only what the cache writes.

mod folder;
mod graph;
mod handle;
mod opened;
mod pack;
mod prune;
mod written;

#[cfg(test)]
mod tests;

pub use folder::{System, Variables, folder};
pub use handle::{DiskCache, DiskCaches};
