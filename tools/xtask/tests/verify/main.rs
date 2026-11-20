// SPDX-License-Identifier: MIT OR Apache-2.0
//! The contract of `cargo xtask verify`, `cargo xtask gen` and `cargo xtask
//! doctor`, end to end, over a fake machine: no program starts, no file is
//! touched, no clock runs. It holds each lint of the workspace and each stage
//! of `verify` with a case that must fail.
//!
//! Where each kind of lint keeps its case:
//!
//! - a lint of the table or a method of `clippy.toml`: a line of
//!   `cases/planted.txt` and its finding in `lints.rs`, which fails while one
//!   has none;
//! - any other stage: its tool's failing output, in `contract.rs` and in the
//!   stage's own tests;
//! - a pinned tool of the dependencies: its moved pin, in `dependencies.rs`;
//! - what a change's tests are: nextest's report for each fault that a
//!   narrower choice of tests misses, in `cases/selection/`, replayed in
//!   `selection.rs`;
//! - a variable that tells a test to rewrite what it compares with: an
//!   environment that sets it, in `rewrite.rs`, and a cargo configuration
//!   that sets it, recorded under `cases/rewrite/`;
//! - the known findings and the trailers: a scratch repository's branch, in
//!   `cases/known/`, beside a control, replayed by `known.rs` and
//!   `weakened.rs`.

mod changes;
mod contract;
mod dependencies;
mod fake;
mod r#gen;
mod known;
mod lints;
mod rewrite;
mod selection;
mod weakened;
