// SPDX-License-Identifier: MIT OR Apache-2.0
//! A checkout on a system without links, read as git reads it: `text.rs`
//! holds that one repository gives one listing with links and without,
//! and when a plain file is a link's text; `taken.rs` how much of such a
//! file is read, and which entry of the index decides for a path that
//! is not merged; and `made.rs` what they prepare.

mod made;
mod taken;
mod text;
