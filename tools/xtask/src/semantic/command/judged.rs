// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run of the command found, before it is printed, and the exit
//! that it earns.

use crate::finding::{Exit, ToolFailure};

use super::Mode;

/// The id of a finding of the command's own: a rule file it cannot read, a
/// rule or a case that names what is not there, a dismissal that dismisses
/// nothing, a rule past its cap.
pub const OWN: &str = "semantic";

/// Holds what a run of the command found, before it is printed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Judged {
    /// Every finding to print on standard output, sorted.
    pub findings: Vec<crate::finding::Finding>,
    /// Whether a finding among them is a rule's that gates: it fails a
    /// run that enforces.
    pub gates: bool,
    /// Whether a finding among them is the command's own: it fails a run
    /// under either mode.
    pub faults: bool,
    /// Every tool that failed.
    pub failures: Vec<ToolFailure>,
    /// Why the far side did not answer, when it did not.
    pub unanswered: Option<String>,
    /// The lines for standard error, each printed after `note: `.
    pub notes: Vec<String>,
}

impl Judged {
    /// Returns a run that holds one tool's failure.
    #[must_use]
    pub fn failed(failure: ToolFailure) -> Self {
        Self {
            failures: vec![failure],
            ..Self::default()
        }
    }

    /// Returns the exit that this run earns under `mode`: a finding of the
    /// command's own, or one that gates where the run enforces, outranks a
    /// failed tool, and a failed tool the far side's silence.
    #[must_use]
    pub fn exit(&self, mode: Mode) -> Exit {
        if self.faults || (self.gates && mode == Mode::Enforce) {
            Exit::Findings
        } else if !self.failures.is_empty() {
            Exit::ToolFailed
        } else if self.unanswered.is_some() {
            Exit::Unanswered
        } else {
            Exit::Clean
        }
    }
}
