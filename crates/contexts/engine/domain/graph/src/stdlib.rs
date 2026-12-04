// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether an import root is of Python's standard library, read from the name alone (10.5, 10.6 and 10.8 of `docs/spec/profile.md`).
//!
//! `names.rs` holds the names: every one that a final Python from
//! Python 3.11.0 on has held, with which Pythons were read, where the
//! names were taken from and how they are brought up to date.

mod names;

pub(crate) use names::{NAMES, READ};

#[cfg(test)]
mod tests;

/// Returns whether `root`, an import root, is of the standard library: a
/// name that the list of the standard library's modules has held for a
/// final version of Python 3.11, Python 3.12, Python 3.13, Python 3.14 or
/// Python 3.15, as `CPython` publishes that list for each.
///
/// The name is compared whole and letter for letter, and nothing else is
/// read: no interpreter is run, and whichever Python a project runs
/// changes no answer. So a name that one of those Pythons held and a
/// later one dropped is of the standard library, and a name that
/// differs from one of them by its case, or that holds one and more
/// besides, as a dotted name does, is not.
///
/// # Examples
///
/// ```
/// use ordy_graph::standard_library;
///
/// assert!(standard_library("os"));
/// assert!(standard_library("distutils"));
/// assert!(!standard_library("requests"));
/// assert!(!standard_library("OS"));
/// ```
#[must_use]
pub fn standard_library(root: &str) -> bool {
    names::NAMES.binary_search(&root).is_ok()
}
