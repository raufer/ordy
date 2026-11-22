// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a law says when a case breaks it.

/// Returns `Ok` where `holds`, and otherwise what failed: the statement of
/// the pages that `holds` states, and the case that broke it.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "a law takes the fact that it asserts first, as `assert!` does"
)]
pub(super) fn law(holds: bool, statement: &str, case: &dyn std::fmt::Debug) -> Result<(), String> {
    if holds {
        Ok(())
    } else {
        Err(format!("{statement} does not hold: {case:?}"))
    }
}

/// Returns what an implementation that refused a well-made selector or rule
/// broke.
pub(super) fn refused(what: &dyn std::fmt::Debug) -> String {
    format!("a selector or rule with no `self` out of place was refused: {what:?}")
}
