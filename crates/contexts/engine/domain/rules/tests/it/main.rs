// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules judged through the crate's public surface, on graphs and rules drawn from seeds: `engine.rs` makes the engine an implementation of the reference model's pages, `laws.rs` holds it to each law of the rules page that it answers, and `components.rs` to the model's acyclic rules on graphs of large components; `findings.rs`, each breach as one diagnostic on a graph written by hand; and `moved.rs`, three moves of a project's history compared across the moves that git finds in them.

mod components;
mod engine;
mod findings;
mod laws;
mod moved;
