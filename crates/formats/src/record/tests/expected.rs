// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the reader expects of each field, as its refusal says it.

use crate::RecordError;

/// What the reader expects of a text.
pub(super) const TEXT: &str = "a text that is not empty";

/// What the reader expects of a mode.
pub(super) const MODES: &str = "`report` or `hold`";

/// What the reader expects of a rule's verdict.
pub(super) const VERDICTS: &str = "`kept`, `possibly_broken`, `broken` or `not_judged`";

/// What the reader expects of a finding's verdict.
pub(super) const FOUND: &str = "`broken` or `possibly_broken`";

/// What the reader expects of a state.
pub(super) const STATES: &str = "`new`, `owed`, `accepted` or `design`";

/// What the reader expects of an edge.
pub(super) const EDGES: &str = "`certain` or `possible`";

/// What the reader expects of a line.
pub(super) const LINE: &str = "a whole number from 1";

/// What the reader expects of a bounded part.
pub(super) const PART: &str = "`count`, how many items it names; `total`, how many there are, never fewer; `truncated`, whether `total` is more than `count`; and the items";

/// What the reader expects of a fingerprint.
pub(super) const TEXTS: &str = "a list of texts";

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
pub(super) const fn field(field: &'static str, expected: &'static str) -> RecordError {
    RecordError::Field { field, expected }
}
