// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow asks of the tool: the plan of a run, the runner's lists
//! of tests compared, and the verdict of `ci-ok`, through `xtask::run` on
//! the fake machine; and the repository's
//! own files, as committed: the table of archives held to the pins, and the
//! workflow held to its structure and, whole, to the tables of `table.rs`
//! and `scripts.rs`; the release's workflow, held whole and to publish
//! from one job alone (`release/`); the benchmark's run, held whole
//! (`bench/`); and every job of every workflow, held to one list of
//! runners (`runners/`).

mod archives;
mod bench;
mod cache;
mod credentials;
mod hardening;
mod listed;
mod plan;
mod refused;
mod release;
mod runners;
mod scripts;
mod secrets;
mod shape;
mod shell;
mod table;
mod unasked;
mod verdict;
mod workflow;

pub(crate) use plan::ask;
pub(crate) use workflow::WORKFLOW;
