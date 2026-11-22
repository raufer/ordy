// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads JSON as the tool reads it, from what a program printed or a harness gave: one value, or every value of a stream, with one clause for a text that is not JSON.
//!
//! Every reader of the tool that says why it cannot read a text reads it
//! through [`read`] or [`values`], so that a text that is not JSON is said
//! one way: the clause `it is not JSON (<what the parser says>)`, which the
//! caller's own sentence carries, and which a reader whose reasons are
//! sentences opens with a capital. A reader that passes over what is not
//! JSON by design, a line of a stream in which a program mixes its own text
//! with its messages, or a text whose failure another part decides, reads
//! it with the parser itself and says so in a comment where it does.

mod read;

pub use read::{read, values};
