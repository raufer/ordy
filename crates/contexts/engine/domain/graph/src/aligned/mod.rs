// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two graphs aligned: the files of a base and of a head paired by their paths, the one bridge between the ids of the two; and their difference, the edges that each holds and the other does not.
//!
//! `paired.rs` pairs the files, and `difference.rs` reads the difference
//! from the alignment.
//!
//! What it keeps to, each with what holds it:
//!
//! - A file of the base and a file of the head are paired where their paths
//!   are the same, and never otherwise; an id never crosses from one graph
//!   to the other but through the pairing. Held by the types, and by
//!   `tests/it/overlays/aligned.rs` against the paths of drawn graphs.
//! - The difference is the edges of the one that the other does not hold,
//!   each told by its two files' paths, its label, its hop word and its
//!   certainty, as a reading of both graphs whole tells them, so that the
//!   difference asked of a graph and its overlay is what a full
//!   recomputation gives. Held by `tests/it/overlays/aligned.rs` on drawn graphs,
//!   overlaid and not.
//! - Its time is linear in the two graphs' files, edge rows and target
//!   sets' files, and in the edges of the files whose edge rows differ: each
//!   target set is paired once, and a file whose edge rows read the same,
//!   by their manners and their targets, is not read edge by edge. Held by
//!   nothing yet.

mod difference;
mod paired;

#[cfg(test)]
mod tests;

pub use difference::Difference;
pub use paired::Alignment;
