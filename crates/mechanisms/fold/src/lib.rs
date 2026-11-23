// SPDX-License-Identifier: MIT OR Apache-2.0
//! The values that a string may take, as closed formal machinery.
//!
//! A [`Value`] answers one question of an expression that computes a string:
//! what strings can it be? It holds at most a [`Width`] of known strings;
//! past the width it is open, and keeps the prefix and the suffix that every
//! one of its strings shares; with neither, it is any string.
//!
//! **A value approximates in one direction: it admits every string that its
//! expression can be,** and it may admit more. Each operation keeps that:
//! [`Value::literal`], [`Value::anything`] for an operand that is not known,
//! [`Value::join`] for alternatives, [`Value::concat`], [`Value::fill`] for a
//! template with values in its holes ([`Part`]), [`Value::joined`] for a
//! sequence with a separator, [`Value::cut`] at a separator ([`At`],
//! [`Keep`], [`Absent`]) and [`Value::slice`] between two marks ([`Mark`]).
//! [`Value::at_most`] is the order of approximation, [`Value::join`] gives
//! the least value of a width that two values are at most, and every
//! operation is monotone. **An expression that no operation here computes
//! is [`Value::anything`], never an approximation made by hand:** only
//! these operations are held to the one direction.
//!
//! An open value is one prefix and one suffix, and no more. Several
//! prefixes side by side, or known text between two unknown parts, cannot
//! be kept within a width by any monotone rule: a set of strings past the
//! width then has two least covers, neither at most the other.
//!
//! Every count is of characters, each a Unicode scalar value: never of
//! bytes, and never of what a reader sees as one letter, so that a
//! combining mark is a character of its own.
//!
//! # Examples
//!
//! ```
//! use ordy_fold::{Shape, Part, Value, Width};
//!
//! let width = Width::DEFAULT;
//! let start = Value::literal("plugins", width);
//! let ends = Value::literal("csv", width).join(&Value::literal("json", width), width);
//!
//! let known = Value::fill(&[Part::Hole(&start), Part::Text("."), Part::Hole(&ends)], width);
//! let open = Value::fill(
//!     &[Part::Hole(&start), Part::Text("."), Part::Hole(&Value::anything())],
//!     width,
//! );
//!
//! assert_eq!(known.strings().collect::<Vec<_>>(), ["plugins.csv", "plugins.json"]);
//! assert_eq!(open.shape(), Shape::Open { prefix: "plugins.", suffix: "" });
//! assert!(known.at_most(&open));
//! assert!(open.admits("plugins.xml") && !open.admits("hooks.xml"));
//! ```

mod combine;
mod cut;
mod value;

pub use combine::Part;
pub use cut::{Absent, At, Keep, Mark};
pub use value::{Shape, Value, Width};
