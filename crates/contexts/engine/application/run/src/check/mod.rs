// SPDX-License-Identifier: MIT OR Apache-2.0
//! A check in the native reading: the default rules judged on the graph of a change's head and on the graph of each of its merge bases (`docs/spec/check.md`).
//!
//! [`answer`] holds the check's answer and its refusals in the engine's own
//! words; [`resolved`] the head's commit and the base's; [`configured`]
//! the configuration at the top; [`unread`] the files that the change
//! touches and the head does not read whole; and [`judging`] the rules
//! judged on both graphs and compared.

mod answer;
mod configured;
mod judging;
mod resolved;
mod unread;

#[cfg(test)]
mod tests;

pub use answer::{
    BaseAsked, Configured, Finding, IgnoredPath, Judged, Judgement, Paid, Side, Split, Totals,
    Undecided, Unjudged, Verdict,
};
pub(crate) use configured::configured;
pub(crate) use judging::{Moves, ruled};
pub(crate) use resolved::resolved;
pub(crate) use unread::{changed, refused as unread_refused};
