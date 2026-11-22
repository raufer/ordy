// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a line of the published language states its format's version: the one rule by which every reader of the crate reads it.

use serde_json::Value;

/// Returns whether `given`, the `format_version` that a line gives, is `version` in its plain spelling, digits alone with no sign, fraction or exponent.
///
/// The parser reads such a spelling, and it alone, as a whole number that
/// is not negative; `1.0`, `1e0`, `-0` and `1e-400` are each read as a
/// fraction, and refused, and so is the text `"1"`.
pub(crate) fn reads_as(given: Option<&Value>, version: u32) -> bool {
    given.and_then(Value::as_u64) == Some(u64::from(version))
}
