// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project's file, as the engine asks for it to be read: what a project's `pyproject.toml` states of its roots (1.23 to 1.31 of `docs/spec/graph.md`).
//!
//! `port.rs` holds the trait, `reading.rs` what it answers, and
//! `memory.rs` its in-memory form. A reading refuses nothing, so the folder
//! holds no error: a file that cannot be read is said in the reading.

mod memory;
mod port;
mod reading;

#[cfg(test)]
mod tests;

pub use memory::MemoryProjects;
pub use port::Projects;
pub use reading::Reading;
