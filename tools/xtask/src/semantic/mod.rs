// SPDX-License-Identifier: MIT OR Apache-2.0
//! Asks a model, through `perch`, what no lint can answer about a change, with `cargo xtask semantic`.
//!
//! A rule is one item of a file under `.perch/rules/`: a sentence that must
//! hold of each file, each method or each test that its `where` covers. The
//! rule files are YAML, and a parser of YAML reads them ([`rules`]). The
//! command puts each rule to the files that a change edited against its
//! base, and perch gives, for each unit it reads there, how sure the model
//! is that the unit breaks the sentence ([`perch`]). A unit fires when that
//! is past the rule's floor, `min`.
//!
//! | Exit | Meaning |
//! |---|---|
//! | `0` | nothing fires that the change brought, or the run only reports what the model found |
//! | `1` | findings on standard output, one a line: the command's own, or, under `IMPORTA_SEMANTIC=enforce`, a rule's that gates |
//! | `2` | a tool failed, or the far side stopped answering after a rule fired |
//! | `3` | the far side did not answer, and nothing had fired: the run fails open, and says so |
//!
//! The mode softens only what the model says. A finding of the command's
//! own, of [`LINT`], is a fault of the tree that a machine knows, and is
//! exit `1` under either mode.
//!
//! What a run does with an answer ([`change`]):
//!
//! - a unit that fires directly under a dismissal with a reason is
//!   dismissed ([`marks`], [`dismiss`]); the reason stands in the file's
//!   text, so the model reads it with the unit, as a person does, and it
//!   can move the answer;
//! - a unit that also fires on the base's text of its file is inherited: it
//!   is shown, and never fails the run ([`change::based`]);
//! - any other unit that fires is a finding, under the rule's own id.
//!
//! A file that a rule covers is read, or the run says why it was not: a
//! failed tool where perch would leave the file out in silence, and a
//! finding of [`LINT`] for a link and for a file that is not text
//! ([`ask::unread`], [`change::questions`]).
//!
//! Each answer is kept under the target directory, by everything that
//! decides it, so that a second run asks only of a file that changed
//! ([`answers`]). perch reads a copy, in a repository of its own under the
//! target directory, which is removed after its scan, and never the tree
//! ([`view`]). It is installed there too, from the lock that pins it,
//! before the first question that a run owes ([`install`], [`package`]).
//! `--calibrate` asks each rule of its labelled cases instead
//! ([`calibrate`], [`cases`]).
//!
//! Everything of the rule files and of their cases that needs no far side
//! is judged whenever they are read, whatever the command is asked, and by
//! the stage `semantic-files` of `verify` ([`rules::whole`]). A rule of whole
//! files that sends a document and has no labelled case, such as one over
//! a part's language, fires on a file by two answers of three askings, and
//! a change's run asks no third where the first two agree
//! ([`change::thrice`]).
//!
//! Not judged, and said where it matters:
//!
//! - which units of an edited file the change itself edited: a rule is
//!   asked of every unit of the file, and a rule that reads past its file
//!   (`sees: calls`) is refused where it is read;
//! - a unit's full identity: perch names a unit by its bare name, so the
//!   units of one name are told apart by their order alone, until the
//!   reader of syntax;
//! - whether a line that reads as a comment is one: a dismissal is read
//!   from the text, line by line;
//! - a test that a macro makes: perch reads no unit inside a macro's call,
//!   so such a test is judged by no rule and is held by review; a note
//!   names each file whose text opens more tests than perch read
//!   ([`change::floor`]);
//! - a rule that its own change weakens or switches off: the base is asked
//!   under the head's rules, and a note names each rule that the change
//!   edits ([`change::edited`]).

pub mod answers;
pub mod ask;
pub mod calibrate;
pub mod cases;
pub mod change;
pub mod dismiss;
pub mod glob;
pub mod install;
pub mod marks;
pub mod package;
pub mod perch;
pub mod report;
pub mod rules;
pub mod view;

use std::io::Write;

use crate::changed::{self, Base};
use crate::context::Context;
use crate::finding::{Exit, ToolFailure};
use crate::render::{self, Format};
use crate::system::System;

/// The id of a finding of the command's own: a rule file it cannot read, a
/// rule or a case that names what is not there, a dismissal that dismisses
/// nothing, a rule past its cap.
pub const LINT: &str = "semantic";

/// The variable that sets whether a finding fails the run.
pub const VARIABLE: &str = "IMPORTA_SEMANTIC";

/// Names what the command is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asking {
    /// Put each rule to the files that the change edited.
    Change,
    /// Put each rule to its labelled cases, `--calibrate`.
    Cases,
}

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

/// Runs `cargo xtask semantic`, prints what it found, and returns its exit.
pub fn command(
    asking: Asking,
    base: &Base,
    format: Format,
    context: &mut Context,
    system: &dyn System,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let (mode, judged) = match Mode::read(system) {
        Err(refused) => (Mode::Report, Judged::failed(refused)),
        Ok(mode) => match asking {
            Asking::Cases => (mode, calibrate::run(context, system)),
            Asking::Change => match changed::read(system, &context.root, base) {
                Err(refused) => (mode, Judged::failed(refused)),
                Ok(change) => {
                    context.change = change;
                    (mode, change::judge(context, system, mode))
                }
            },
        },
    };
    match print(&judged, format, out, err) {
        Ok(()) => judged.exit(mode),
        Err(_) => Exit::ToolFailed,
    }
}

/// Writes the findings to `out`, and the failed tools and the notes to `err`.
fn print(
    judged: &Judged,
    format: Format,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> std::io::Result<()> {
    for found in &judged.findings {
        writeln!(out, "{}", render::finding(found, format))?;
    }
    for failure in &judged.failures {
        writeln!(err, "{failure}")?;
    }
    for note in &judged.notes {
        writeln!(err, "note: {note}")?;
    }
    Ok(())
}
