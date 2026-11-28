// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case's first layer: its graphs, rules and expectations read from its TOML, and judged on an implementation of the pages.
//!
//! The layer is a table of `graphs`, `rules`, `judged` and `selected`, and
//! of no other key. `graphs.rs` reads the graphs, `written.rs` a graph given
//! as its codebase is written, `rules.rs` the selectors
//! and the rules, `expected.rs` what each rule and each selector is expected
//! to give, what of a rule's declaration matches nothing among it, and
//! `judge.rs` asks the implementation and holds each answer to what the
//! case expects, exactly.

mod expected;
pub(crate) mod fields;
mod graphs;
mod judge;
mod rules;
mod written;

pub(crate) use fields::At;
pub(crate) use judge::{Held, first_layer};
pub(crate) use written::placed;
