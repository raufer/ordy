// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which `try` clauses catch an import's failure, and which of its failures, by the class that Python raises for it (2.60 of `docs/spec/graph.md`).

use serde::{Deserialize, Serialize};

/// The class that Python raises for an import's failure: `ModuleNotFoundError`
/// where a module that the statement asks for is found nowhere, and a plain
/// `ImportError` where a module is found and lacks the name imported from
/// it, or where a relative name goes beyond the top of its package.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Raised {
    /// `ModuleNotFoundError`, a subclass of `ImportError`.
    #[default]
    ModuleNotFoundError,
    /// A plain `ImportError`.
    ImportError,
}

/// Which of an import's failures a `try` clause catches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Catches {
    /// Every one: a handler with no type, or of `ImportError` or a base of
    /// it, `Exception` or `BaseException`.
    ImportError,
    /// Only those that raise `ModuleNotFoundError`: a handler of it alone.
    ModuleNotFoundError,
}

impl Catches {
    /// Returns whether a clause that catches so catches a failure that
    /// raises `raised`: a class catches its own instances and those of its
    /// subclasses.
    #[must_use]
    pub const fn covers(self, raised: Raised) -> bool {
        match (self, raised) {
            (Self::ImportError, _) | (Self::ModuleNotFoundError, Raised::ModuleNotFoundError) => {
                true
            }
            (Self::ModuleNotFoundError, Raised::ImportError) => false,
        }
    }
}

/// A `try` clause that catches an import's failure: its index among the
/// enclosures, and which of the failures it catches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Catching {
    /// The clause, by its index among the enclosures.
    pub clause: u32,
    /// Which failures it catches.
    pub catches: Catches,
}
