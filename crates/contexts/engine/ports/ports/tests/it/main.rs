// SPDX-License-Identifier: MIT OR Apache-2.0
//! The crate through its public surface: the in-memory form of each trait
//! passes that trait's suite, as every adapter does, and the reading of a
//! tree's links through is held equal to the reference model's.

mod cache;
mod parser;
mod project;
mod recording;
mod through;
mod tree;
