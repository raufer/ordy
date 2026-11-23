// SPDX-License-Identifier: MIT OR Apache-2.0
//! The facts of one file, whole: its header, and what it defines, imports
//! and lists, each in the order that the file writes it.

use serde::{Deserialize, Serialize};

use super::definition::Definition;
use super::header::Header;
use super::import::Import;
use super::names::Names;

/// Holds what one file says, as written, from its bytes and its extractor
/// alone.
///
/// Each list is in the order that the file writes its items, so that the
/// same bytes give the same facts whatever reads them, and in whatever
/// order a tree's files are read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facts {
    /// What read the file, which bytes, and how far.
    pub header: Header,
    /// Each class, function and assigned name that the file defines.
    pub definitions: Vec<Definition>,
    /// Each name that the file's import statements import.
    pub imports: Vec<Import>,
    /// Each statement at the module's top level that sets, extends, removes
    /// from or deletes its `__lazy_modules__`.
    pub lazy_modules: Vec<Names>,
    /// Each statement at the module's top level that sets, extends, removes
    /// from or deletes its `__all__`.
    pub all: Vec<Names>,
}
