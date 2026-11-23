// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selector of `docs/spec/selector.md`: what a selector is, and the set that it names on a reading of a graph.
//!
//! `set.rs` holds a [`Selector`]; `evaluate.rs` the [`Reading`] it is
//! asked on, the member in hand that `self` names, and the set it names.

mod evaluate;
mod set;

#[cfg(test)]
mod tests;

pub(crate) use evaluate::names;
pub use evaluate::{Binding, Reading, Unbound, evaluate};
pub use set::{Own, Selector};
