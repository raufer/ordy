// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stop: `verify --fast` over what the change touches, under one lock
//! for the machine, and what the agent is told of it ([`decide`]).
//!
//! | What happened | What the agent is told |
//! |---|---|
//! | the turn already went on once because a stop was answered | nothing, and the turn ends: `verify` is not run |
//! | no finding | nothing |
//! | findings | every finding, as `verify` printed it, and the turn goes on once |
//! | `verify` did not run, or a tool of it failed and nothing was found | that `verify` did not run, and why; the agent is not held |
//!
//! The lock is one file for the machine ([`lock_file`]), so that the stops of
//! many sessions run one after another; a stop that does not have it within
//! [`LOCK_WAIT`] says so and judges nothing. The time limit is the shim's:
//! it ends this program, and with it the lock.

use std::path::PathBuf;
use std::time::Duration;

use crate::changed::{self, Base};
use crate::context::Context;
use crate::finding::Exit;
use crate::hook::event::{Reply, Turn};
use crate::render::Format;
use crate::stage::Scope;
use crate::stages;
use crate::system::System;

/// How long a stop waits for the lock before it gives up.
pub const LOCK_WAIT: Duration = Duration::from_secs(45);

/// What the agent is told to run when `verify` did not.
const BY_HAND: &str = "Run `cargo xtask verify --fast` before you finish, and mend what it finds.";

/// Names what became of `verify` at a stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ran {
    /// It ran to its end, and printed these findings: none when clean.
    Judged(Vec<String>),
    /// It did not run, or did not judge; the text says why, as sentences.
    Not(String),
}

/// Returns what the agent is told: every finding once, nothing when clean,
/// and that `verify` did not run when it did not.
#[must_use]
pub fn decide(ran: &Ran) -> Reply {
    match ran {
        Ran::Judged(findings) if findings.is_empty() => Reply::Silent,
        Ran::Judged(findings) => Reply::Findings(format!(
            "`cargo xtask verify --fast` found {} finding(s). Mend each one, then end the turn again:\n{}",
            findings.len(),
            findings.join("\n")
        )),
        Ran::Not(why) => Reply::Unjudged(format!(
            "`verify` did not run at this stop. {why} {BY_HAND}"
        )),
    }
}

/// Answers a stop: nothing when the turn already went on once, else what
/// [`decide`] makes of the run.
#[must_use]
pub fn answer(turn: Turn, system: &dyn System) -> Reply {
    match turn {
        Turn::Continued => Reply::Silent,
        Turn::First => decide(&run(system)),
    }
}

/// Returns the one file that every stop of the machine locks: under the
/// caller's cache folder, else under the build folder of the checkout.
#[must_use]
pub fn lock_file(context: &Context, system: &dyn System) -> PathBuf {
    let cache = system
        .var("XDG_CACHE_HOME")
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            system
                .var("HOME")
                .filter(|folder| !folder.is_empty())
                .map(|home| PathBuf::from(home).join(".cache"))
        });
    cache.map_or_else(
        || context.scratch("hook").join("stop.lock"),
        |cache| cache.join("importa").join("stop.lock"),
    )
}

/// Runs the lints over what the change touches, as `verify --fast` does,
/// under the lock.
fn run(system: &dyn System) -> Ran {
    let mut context = match Context::load(system) {
        Ok(context) => context,
        Err(failed) => return Ran::Not(failed.to_string()),
    };
    let file = lock_file(&context, system);
    let _held = match system.lock(&file, LOCK_WAIT) {
        Ok(Some(held)) => held,
        Ok(None) => {
            return Ran::Not(format!(
                "Another run of `verify` held the lock `{}` for {} s.",
                file.display(),
                LOCK_WAIT.as_secs()
            ));
        }
        Err(why) => {
            return Ran::Not(format!(
                "The lock `{}` could not be taken: {why}.",
                file.display()
            ));
        }
    };
    context.change = match changed::read(system, &context.root, &Base::Default) {
        Ok(change) => change,
        Err(failed) => return Ran::Not(failed.to_string()),
    };
    let graph = stages::graph::Graph::read(&context, system);
    let stages = stages::standard(&graph);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = crate::verify(
        &stages,
        Scope::Lints,
        Format::Text,
        &context,
        system,
        &mut out,
        &mut err,
    );
    let lines = |bytes: &[u8]| -> Vec<String> {
        String::from_utf8_lossy(bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    match exit {
        Exit::Clean | Exit::Findings => Ran::Judged(lines(&out)),
        Exit::ToolFailed => {
            let failed: Vec<String> = lines(&err)
                .into_iter()
                .filter(|line| line.starts_with("tool `"))
                .collect();
            Ran::Not(format!(
                "It found nothing, and {} tool(s) of it failed: {}",
                failed.len(),
                failed.join(" ")
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Ran, decide};
    use crate::hook::event::Reply;

    /// A clean run says nothing, and a run with findings carries each one.
    ///
    /// Scenario: a run with no finding, then a run with two findings.
    ///
    /// Expected behavior:
    /// - the clean run is answered with nothing;
    /// - the other is answered with the count and both lines, each as it
    ///   was printed, in order.
    #[test]
    fn a_clean_run_says_nothing_and_findings_are_carried_whole() {
        assert_eq!(decide(&Ran::Judged(Vec::new())), Reply::Silent);
        assert_eq!(
            decide(&Ran::Judged(vec![
                "[rustfmt] a.rs:1: One. — fix: Do.".to_owned(),
                "[E0425] b.rs:7: Two. — fix: Do.".to_owned(),
            ])),
            Reply::Findings(
                "`cargo xtask verify --fast` found 2 finding(s). Mend each one, then end the turn again:\n[rustfmt] a.rs:1: One. — fix: Do.\n[E0425] b.rs:7: Two. — fix: Do."
                    .to_owned()
            )
        );
    }

    /// A run that did not happen is told, with why and what to run.
    ///
    /// Scenario: `verify` could not run, for a stated reason.
    ///
    /// Expected behavior:
    /// - the answer says that `verify` did not run, gives the reason, and
    ///   names the command to run by hand;
    /// - it is not the answer that carries findings.
    #[test]
    fn a_run_that_did_not_happen_is_told_with_why() {
        assert_eq!(
            decide(&Ran::Not("The lock was held.".to_owned())),
            Reply::Unjudged(
                "`verify` did not run at this stop. The lock was held. Run `cargo xtask verify --fast` before you finish, and mend what it finds."
                    .to_owned()
            )
        );
    }
}
