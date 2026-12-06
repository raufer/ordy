// SPDX-License-Identifier: MIT OR Apache-2.0
//! The evaluator: a rule set judged on one graph, each set asked once and one closure for each view, the strict reading first and the lenient one only for the rules that it finds broken (sections 1 to 6 of `docs/spec/rules.md`).
//!
//! `asked.rs` asks each set once; `plan.rs` reads what each rule asks
//! and groups the rules by their view; `reaching.rs` judges a group of
//! forbids and acyclic rules on one closure of their view, and proves
//! each breach by its chain; `naming.rs` judges a forbid with
//! `direct = true` by the edges into its second set; `units.rs` asks the
//! unit graph where its cost bound says that it pays; `reading.rs` holds
//! the two readings, and `whole.rs` judges a rule set with them.

mod asked;
mod naming;
mod plan;
mod reaching;
mod reading;
mod units;
mod whole;

#[cfg(test)]
mod tests;

pub(crate) use asked::{Asked, universe_files};
pub(crate) use reading::Reading;
pub use units::{OnUnits, on_units};
pub use whole::{judge, judge_all};
