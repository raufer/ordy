// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads JSON as the tool reads it, from what a program printed or a harness gave: one value, or every value of a stream, with one clause for a text that is not JSON.
//!
//! Every reader of the tool reads its JSON through [`read`] or [`values`],
//! so that a text that is not JSON is said one way: the clause `it is not
//! JSON (<what the parser says>)`, which the caller's own sentence carries,
//! and which a reader whose reasons are sentences opens with a capital.

mod read;

pub use read::{read, values};
