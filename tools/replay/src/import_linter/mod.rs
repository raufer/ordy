// SPDX-License-Identifier: MIT OR Apache-2.0
//! import-linter's verdicts, the first oracle's answers, read into the comparer's one form.
//!
//! The oracle speaks of contracts, which are import-linter's word: here a
//! contract is read as a rule, its id as the rule's, each breaching pair
//! as a breach's fingerprint, and each proof listed for a pair as a direct
//! import or a chain's length. [`read`] says what the reader reads.

mod proofs;
mod read;

#[cfg(test)]
mod tests;

pub use read::{ACYCLIC, FORMAT, VERSION, read};
