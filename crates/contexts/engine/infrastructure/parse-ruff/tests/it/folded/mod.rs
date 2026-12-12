// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folded strings: each computed string's value, folded under the names
//! that its file binds plainly, and kept where it may name a module or a
//! package; one file for the forms, the templates, the scopes, the anchors,
//! what lets a file bind names unseen, and what is kept, and where; the
//! calls whose argument names modules, read so (`called.rs`); and Python's
//! own answers, recorded; `stated.rs` states them.

mod anchors;
mod called;
mod forms;
mod kept;
mod recorded;
mod scopes;
mod stated;
mod templates;
mod unseen;

pub(crate) use stated::{known, open, stated, values};
