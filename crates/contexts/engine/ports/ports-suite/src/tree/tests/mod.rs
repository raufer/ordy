// SPDX-License-Identifier: MIT OR Apache-2.0
//! The suite's own proof: a tree that lies in one way fails the check that
//! holds that way, and a tree that does not lie passes every check.
//!
//! `planted.rs` holds the tree that lies, the in-memory form behind one lie
//! at a time, and `history.rs` the history that lies; `listing.rs`,
//! `refusals.rs`, `changes.rs` and `revisions.rs` hold the lies that each
//! file of checks must find, `links.rs` the tree that lies of its links,
//! its lies and its control, `folders.rs` the disk that lies and its
//! lies, `ignoring.rs` the tree that answers its ignore rules truly and
//! one that lies of them, and `honest.rs` the control of the other checks.

mod changes;
mod folders;
mod history;
mod honest;
mod ignoring;
mod links;
mod listing;
mod planted;
mod refusals;
mod revisions;
