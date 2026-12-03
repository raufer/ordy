// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run keeps of a file's facts, and what writing a cache did.

/// Names the facts that a run keeps for a file: those that the cache gave
/// it, or those that it made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The facts that the cache gave for the file's content id, kept as
    /// they were read.
    AsRead,
    /// Facts that the run made, as the codec's bytes.
    Made(Vec<u8>),
}

/// Says what writing a cache did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stored {
    /// What the run kept is what was read: nothing was written.
    Unchanged,
    /// What the run kept was written, for the next run of the place.
    Written,
    /// What the run kept could not be written, for the reason given, and
    /// the next run of the place reads what an earlier run kept.
    NotWritten(String),
}
