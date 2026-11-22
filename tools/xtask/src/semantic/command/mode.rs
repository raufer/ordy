// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether what the model found fails the run, as the variable
//! `IMPORTA_SEMANTIC` sets it.

use crate::finding::ToolFailure;
use crate::system::System;

/// The variable that sets whether a finding fails the run.
pub const VARIABLE: &str = "IMPORTA_SEMANTIC";

/// Names whether what the model found fails the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// A rule's findings are printed, and do not fail the run.
    Report,
    /// A finding of a rule that gates is exit `1`.
    Enforce,
}

impl Mode {
    /// Reads the mode from [`VARIABLE`]: `report` when it is not set.
    ///
    /// # Errors
    ///
    /// Returns a failure of `xtask` for a value that is neither mode.
    pub fn read(system: &dyn System) -> Result<Self, ToolFailure> {
        match system.var(VARIABLE).as_deref() {
            None | Some("report") => Ok(Self::Report),
            Some("enforce") => Ok(Self::Enforce),
            Some(other) => Err(ToolFailure::new(
                "xtask",
                &format!("`{VARIABLE}` is `{other}`, which names no mode."),
                &format!("Set `{VARIABLE}` to `report` or to `enforce`, or unset it."),
            )),
        }
    }

    /// Returns the mode's name, as [`VARIABLE`] spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Report => "report",
            Self::Enforce => "enforce",
        }
    }
}
