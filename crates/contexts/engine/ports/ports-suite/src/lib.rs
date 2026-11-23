// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every adapter of a port must do.
//!
//! Each trait of `ports` has its folder here: what a test says that the
//! tree it prepared holds, and the checks that every adapter of the trait
//! passes, as functions that a test calls with its adapter. A check panics
//! where the adapter fails it, as an assertion does, and each is named
//! `assert_…`. Only tests depend on this crate.

pub mod parser;
pub mod tree;
