// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaves `why`, `reach` and `dependents` share: how a leaf is declared, how its words and options become the question, and what it returns with the next actions made from what the application found.
//!
//! `leaf.rs` holds the declaration, `args.rs` the question read from the
//! command line, `run.rs` the answer, and `next.rs` the next actions.

mod args;
mod leaf;
mod next;
mod run;

#[cfg(test)]
mod tests;

pub(crate) use leaf::{Declared, Of, command};
