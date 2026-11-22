// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the laws: `harness.rs` holds the harness like a guard; `laws.rs` runs each law on the model and on the implementation of `wrong.rs` that is wrong for it; `caught.rs` runs a law on each implementation of `planted.rs`, and the model against `brute.rs`, the pages read by brute force; `random.rs` holds the source of numbers to its seed; `strategy.rs` the strategies to their stated shares.

mod brute;
mod caught;
mod harness;
mod laws;
mod planted;
mod random;
mod strategy;
mod wrong;
