// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of the three pages, each a property of any [`Implementation`] on random graphs and rules, and the harness that runs one.
//!
//! `implementation.rs` holds what an implementation answers, and the
//! [`Model`]'s answers; `harness.rs` runs a property over a range of seeds
//! and gives an [`Outcome`]; `random.rs` and `strategy.rs` make the cases; `held.rs` says what
//! broke a law.
//! Each other file is one law, named for it: `l3.rs` the three verdicts,
//! `l4.rs` the signs, `l5.rs` the algebra of selectors, `l6.rs` the unit
//! graph, `l8.rs` order, `l11.rs` two graphs compared.

mod harness;
mod held;
mod implementation;
mod l11;
mod l3;
mod l4;
mod l5;
mod l6;
mod l8;
mod random;
mod strategy;

#[cfg(test)]
mod tests;

pub use harness::{Case, Outcome, check};
pub use implementation::{Implementation, Model};
pub use l3::l3_verdicts_are_three_valued;
pub use l4::l4_a_rule_holds_where_its_sign_says;
pub use l5::l5_selectors_are_an_algebra;
pub use l6::l6_the_unit_graph_proves_kept_alone;
pub use l8::l8_no_answer_depends_on_order;
pub use l11::l11_a_head_is_compared_with_its_base_by_identity;
pub use random::Random;
pub use strategy::{
    Hand, Mix, between, changed, graph, larger, learnt, rule, selector, shuffled, shuffled_rule,
    smaller, subject,
};
