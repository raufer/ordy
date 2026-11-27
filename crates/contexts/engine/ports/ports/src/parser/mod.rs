// SPDX-License-Identifier: MIT OR Apache-2.0
//! A parser, as the engine asks for one: what reads one file's bytes into
//! its facts.
//!
//! `port.rs` holds the trait, `memory.rs` its in-memory form, and
//! `declared.rs` the encoding that a file declares for itself, which an
//! answer that a file is encoded is held to. A parser refuses nothing, so
//! the folder holds no error: what it cannot read is said in the facts
//! themselves.

mod declared;
mod memory;
mod port;

#[cfg(test)]
mod tests;

pub use declared::declared_encoding;
pub use memory::MemoryParser;
pub use port::Parser;
