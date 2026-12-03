// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cache on disk: what is kept by its key, and the frozen graph's file mapped into memory.
//!
//! An adapter of the engine's `infrastructure`. It holds what a run kept of
//! a tree's facts today: [`DiskCaches`] gives the cache of a tree's place,
//! a [`DiskCache`], from one pack for each tree, in a folder that
//! [`folder`] finds from the variables that a host reads; the frozen
//! graph's file arrives beside it. A pack is read whole and written whole,
//! and what cannot be read is read as nothing kept.

mod cache;

pub use cache::{DiskCache, DiskCaches, System, Variables, folder};
