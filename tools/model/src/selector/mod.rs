// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selector of `docs/spec/selector.md`: what a selector is, and the set that it names on a reading of a graph.
//!
//! `set.rs` holds a [`Selector`]; `path.rs` what its paths, globs and
//! dotted names stand for; `named.rs` the [`Set`] that one names, of files
//! and external packages or of units; `evaluate.rs` the [`Reading`] it is
//! asked on, the member in hand that `self` names, and the set it names.

mod evaluate;
mod named;
mod path;
mod set;

#[cfg(test)]
mod tests;

pub(crate) use evaluate::names;
pub use evaluate::{Binding, Reading, Unbound, evaluate, set};
pub use named::{Node, Nodes, Set};
pub use path::{holds_package, is_named, names as path_names};
pub use set::{Own, Selector};
