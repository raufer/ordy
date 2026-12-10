// SPDX-License-Identifier: MIT OR Apache-2.0
//! The workflow of the benchmark, `bench.yml`, held whole: its scripts
//! (`scripts.rs`), its steps and every other key (`table.rs`), and the tests
//! that hold the committed file equal to them (`workflow.rs`); and held to
//! admit no credential by its own allow-lists (`credentials.rs`), whatever
//! its tables say, with each way in planted (`planted.rs`).

mod credentials;
mod planted;
mod scripts;
mod table;
mod workflow;

pub(super) use credentials::reaching;
