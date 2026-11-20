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
//! - a lint of the map (`MAP-001` to `MAP-007`, `MAP-012`): a stand-in
//!   workspace recorded under `cases/map/`, or `cases/deny/` for `MAP-006`,
//!   and its finding in `map.rs` or `dependencies.rs`; which crate a section
//!   or a dependency names, in `map_places.rs`; what the stage does around
//!   its judgments, in `map_stage.rs`;
//! - `UPSTREAM-001`: a stand-in `upstream/` in a scratch repository,
//!   recorded under `cases/upstream/` and replayed in `upstream.rs`; what no
//!   recorded run reaches, in `upstream/stage.rs` and `upstream/base.rs`;
//! - what the workflow asks of the tool: a row of the archives that is not
//!   as its pin, planted in `src/ci/archives/tests.rs`; a run's list of
//!   jobs for each way it must not be green, in `ci/verdict.rs`; each way
//!   of weakening the workflow, planted in a copy of it, in `ci/shape.rs`;
//!   `ci/` holds the committed table and workflow to the same judgments.

mod changes;
mod ci;
mod contract;
mod dependencies;
mod fake;
mod r#gen;
mod lints;
mod map;
mod map_places;
mod map_stage;
mod rewrite;
mod selection;
mod upstream;
