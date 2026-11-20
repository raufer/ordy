// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of lints, held to the tree: every row has a case that must
//! fail and a hub that states it (`census.rs`), and `cargo xtask explain`
//! prints a row or refuses an id that the table lacks (`explain.rs`).

mod census;
mod explain;
