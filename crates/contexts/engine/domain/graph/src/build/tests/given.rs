// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the builder's tests give a builder: an edge by an import statement.

use crate::{Builder, Certainty, Loads};

/// The label that these tests give their edges.
pub(super) const STATEMENT: &str = "import statement";

/// Gives `builder` a certain edge at import, by an import statement.
pub(super) fn edge(builder: &mut Builder, from: &str, to: &str) {
    builder.edge(from, to, Certainty::Certain, Loads::AtImport, STATEMENT);
}
