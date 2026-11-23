// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every adapter of a tree must do: `prepared.rs` holds what a test
//! says that its tree holds, and the two trees that every adapter is given,
//! and `checks.rs` the checks.

mod checks;
mod prepared;

#[cfg(test)]
mod tests;

pub use checks::{
    assert_follows_bytes, assert_holds, assert_knows_no, assert_refuses, assert_tells,
};
pub use prepared::{Prepared, Stands};
