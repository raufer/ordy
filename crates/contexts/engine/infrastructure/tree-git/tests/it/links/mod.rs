// SPDX-License-Identifier: MIT OR Apache-2.0
//! A checkout on a system without links, read as git reads it: `text.rs`
//! holds that one repository gives one listing with links and without,
//! and when a plain file is a link's text; `taken.rs` how much of such a
//! file is read, that one which cannot be read fails the listing, and
//! which entry of the index decides for a path that is not merged;
//! `rules.rs` that such a file states no exclude rules; `through.rs`
//! that a working tree's links, as links and as plain files, are read
//! through to the reading that the suite writes out; and `made.rs` what
//! they prepare.

mod made;
mod rules;
mod taken;
mod text;
mod through;
