// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree as the lints read it: a part's own line, the places and their
//! children, a chain, a class, and a hub that cannot be read, in `parts`.
//! What the walk enters, which names exist and which hub is a link are in
//! `walk`, and what git ignores in `ignored`.

mod ignored;
mod parts;
mod walk;
