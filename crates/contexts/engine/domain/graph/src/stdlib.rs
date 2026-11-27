// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether an import root is of Python's standard library, read from the name alone (10.5 and 10.6 of `docs/spec/profile.md`).
//!
//! `names.rs` holds the names, as `CPython` publishes them for each release
//! line from 3.11 to 3.15, with where they come from and how they are
//! brought up to date.

mod names;

#[cfg(test)]
mod tests;

/// Returns whether `root`, an import root, is of the standard library: a
/// name that the list of the standard library's modules holds, as `CPython`
/// publishes it with a release, for a release of any of the lines 3.11,
/// 3.12, 3.13, 3.14 and 3.15.
///
/// The name is compared whole and letter for letter, and nothing else is
/// read: no interpreter is run, and a name has one answer for every
/// codebase. So a name that one line alone holds is of the standard
/// library, and a name that differs from one of them by its case, or
/// that holds one and more besides, as a dotted name does, is not.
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
