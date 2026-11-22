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
//! own, of [`OWN`], is a fault of the tree that a machine knows, and is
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
//! finding of [`OWN`] for a link and for a file that is not text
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
mod command;
pub mod dismiss;
pub mod glob;
pub mod install;
pub mod marks;
pub mod package;
pub mod perch;
pub mod report;
pub mod rules;
pub mod view;

pub use command::{Asking, Judged, Mode, OWN, VARIABLE, command};
