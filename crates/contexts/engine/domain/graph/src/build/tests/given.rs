// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the builder's tests give a builder: a certain edge at import with no line, by an import statement or by a label of the test's own.

use crate::{Builder, Certainty, Loads};

/// The label that these tests give their edges.
pub(super) const STATEMENT: &str = "import statement";

/// Gives `builder` a certain edge at import, by an import statement.
pub(super) fn edge(builder: &mut Builder, from: &str, to: &str) {
    labelled(builder, from, to, STATEMENT);
}

/// Gives `builder` a certain edge at import, known by `label`.
pub(super) fn labelled(builder: &mut Builder, from: &str, to: &str, label: &str) {
    let (certain, at_import) = (Certainty::Certain, Loads::AtImport);
    builder.edge(from, to, certain, at_import, label, None);
}
