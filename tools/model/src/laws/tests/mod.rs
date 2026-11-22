// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the laws: `harness.rs` holds the harness like a guard; `laws.rs` runs each law on the model and on the implementation of `wrong.rs` that is wrong for it; `random.rs` holds the source of numbers to its seed.

mod harness;
mod laws;
mod random;
mod wrong;
