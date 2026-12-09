// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules of `docs/spec/rules.md`: the three forms, their breaches and proofs, the sign of each rule, the three verdicts, the unit graph, two graphs compared with what is paid and the cause of each new breach, and what of a declaration matches nothing.
//!
//! `rule.rs` holds a [`Rule`]; `universe.rs` its [`Universe`], and the
//! [`Plain`] selector that names one; `cut.rs` the edges that a rule judged
//! with a [`Cut`] does not follow; `breach.rs` a [`Breach`] with its
//! [`Identity`] and [`Proof`]; `read.rs` what one reading of a graph finds;
//! `sign.rs` the sign of a rule; `verdict.rs` the two readings and the
//! [`Judgment`]; `units.rs` what the unit graph shows; `compare.rs` a head's
//! breaches against a base's, and what of the base is paid; `paired.rs` the
//! external packages of the two paired; `moved.rs` their files paired, by
//! their paths and across the [`Moves`] of a change; `cause.rs` the cause of a new
//! breach; `declared.rs` what of a rule's declaration
//! matches nothing on a head, [`Unmatched`]; `fault.rs`, for the tests alone, the faults
//! that the model can be made to carry.

mod breach;
mod cause;
mod compare;
mod cut;
mod declared;
#[cfg(test)]
pub(crate) mod fault;
mod moved;
mod paired;
mod read;
mod refused;
mod rule;
mod sign;
mod units;
mod universe;
mod verdict;

#[cfg(test)]
mod tests;

pub use breach::{Breach, Identity, Member, Proof};
pub use cause::{Step, cause, joined, steps};
pub use compare::{Compared, State, Stated, compare, compared, is_paid, state};
pub use cut::Cut;
pub use declared::{Declared, Unmatched, declared};
pub use moved::{Moved, Moves, moved, named};
pub use paired::{Paired, paired};
pub use read::{read, read_without};
pub use refused::Misplaced;
pub use rule::{Forbids, Form, Grain, Rule, Side, Subject};
pub use sign::{Holds, Sign, holds};
pub use units::{OnUnits, on_units};
pub use universe::{Plain, Universe};
pub use verdict::{Judgment, Verdict, judge, judge_without, judgment, lenient, strict};
