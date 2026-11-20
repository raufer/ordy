// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tool's own words for what a harness tells a hook and for what a hook
//! answers. A host's file reads its harness's input into an [`Event`] and
//! spells a [`Reply`] in its harness's form; every decision is made on these
//! two types and knows no harness.

/// Names whether a person is asked before the session writes a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    /// The host does not say that nobody is asked.
    Attended,
    /// The host says that nobody is asked, or does not say who is.
    Unattended,
}

/// Names whether the turn already went on because a stop was answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// The agent ends the turn, and no stop of it was answered yet.
    First,
    /// The turn already went on once because a stop was answered.
    Continued,
}

/// Holds what a harness tells a hook, less everything no decision reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The agent is about to end its turn.
    Stop {
        /// Whether the turn already went on once because a stop was answered.
        turn: Turn,
    },
    /// The agent is about to run a shell command.
    Shell {
        /// The command line, as the agent wrote it.
        command: String,
    },
    /// The agent is about to write a file.
    Edit {
        /// The file, as the harness names it.
        path: String,
        /// Whether a person is asked before the write.
        session: Session,
    },
    /// A session starts, or goes on after its context was compacted.
    Start,
}

/// Holds what a hook answers. Each answer but [`Reply::Silent`] belongs to
/// one event, so a host spells it without being told the event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Nothing: the turn ends, the call goes ahead, no context is added.
    Silent,
    /// To a stop: the turn goes on once, with every finding of `verify`.
    Findings(String),
    /// To a stop: `verify` did not run; the agent is told once and is not
    /// held.
    Unjudged(String),
    /// To a call: it is refused; the text says why and what to run instead.
    Refused(String),
    /// To a session's start: the rules that the changed files are due.
    Rules(String),
}
