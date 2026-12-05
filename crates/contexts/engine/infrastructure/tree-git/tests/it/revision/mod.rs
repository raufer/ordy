// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree at a fixed revision, read from the repository's objects with
//! no checkout: `held.rs` what it holds, whatever stands on disk, and by
//! which ids; `named.rs` how a name is read through tags and with no
//! replacement; `odd.rs` the names that git records and no checkout of
//! every system can hold, and those that it refuses; `refused.rs` the
//! histories that are cut, the names that name nothing and the objects
//! that a repository does not hold. `objects.rs` writes the objects that
//! `git` itself would not.

mod held;
mod named;
mod objects;
mod odd;
mod refused;

pub(crate) use objects::{recorded, tree_of, written};
