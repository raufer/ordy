// SPDX-License-Identifier: MIT OR Apache-2.0
//! The memory of a tree's folders, kept by one tree and given to the next:
//! after each change that the memory could hide, the tree given it lists
//! what a tree given none lists, and what git lists. `names.rs` holds the
//! changes of a folder's names and of what stands at them, `rules.rs` the
//! changes of what decides the listing beside the names, and `times.rs`
//! the stamps: a file's own, a folder's not settled or from the future,
//! a folder above made a link, a folder closed, and a memory damaged;
//! `given.rs` holds what they make and compare.

mod given;
mod names;
mod rules;
mod times;
