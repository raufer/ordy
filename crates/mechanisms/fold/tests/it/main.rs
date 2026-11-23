// SPDX-License-Identifier: MIT OR Apache-2.0
//! The crate through its public surface: the differential against brute force, the laws as properties of any domain, and the wrong domains that each law catches.
//!
//! `domain.rs` holds what a domain answers, and the crate's own; `tree.rs`
//! an expression, every string that it can be by enumeration, and its value
//! in a domain; `exact.rs` what a cut gives of one string, written apart
//! from the crate; `random.rs` the seeded strategies; `census.rs` what a
//! run drew; `laws.rs` each law as a function of any domain;
//! `differential.rs`, `held.rs` and `wrong.rs` the tests.

mod census;
mod differential;
mod domain;
mod exact;
mod held;
mod laws;
mod random;
mod tree;
mod wrong;
