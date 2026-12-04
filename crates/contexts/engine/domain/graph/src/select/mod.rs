// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector: its text read and written in its canonical form, why a text writes none, the sets that selectors name, and its parts with the sign of each place.

mod among;
mod canonical;
mod evaluate;
mod parts;
mod path;
mod read;
mod refusal;
mod selector;
mod set;
mod words;

#[cfg(test)]
mod tests;

pub use evaluate::{Binding, Signs, Unbound};
pub use parts::{Part, Sign};
pub use refusal::{Place, Reason, Refusal};
pub use selector::Selector;
pub use set::Set;
