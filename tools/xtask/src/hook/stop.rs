// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stop: `verify --fast` over what the change touches, under one lock
//! for the machine, and what the agent is told of it ([`decide`]).
//!
//! | What happened | What the agent is told |
//! |---|---|
//! | the turn already went on once because a stop was answered | nothing, and the turn ends: `verify` is not run |
//! | no finding | what the branch still owes, to commit or to ship, once for each state ([`landing`]); else nothing |
//! | findings | every finding, as `verify` printed it, and the turn goes on once |
//! | `verify` did not run, or a tool of it failed and nothing was found | that `verify` did not run, and why, with the failed tool's own line; the turn goes on once, and the next stop ends it |
//!
//! The lock is one file for the machine ([`lock_file`]), so that the stops of
//! many sessions run one after another; a stop that does not have it within
//! [`LOCK_WAIT`] says so and judges nothing, and names the command that runs
//! the same lints with no lock. The time limit is the shim's: it ends this
//! program, and with it the lock.

use std::path::PathBuf;
use std::time::Duration;

use crate::changed::Base;
use crate::context::Context;
use crate::finding::Exit;
use crate::hook::event::{Reply, Turn};
use crate::hook::landing;
use crate::render::Format;
use crate::stage::Scope;
use crate::stages;
use crate::system::System;

/// How long a stop waits for the lock before it gives up.
pub const LOCK_WAIT: Duration = Duration::from_secs(45);

/// What the agent is told to run when the lock alone kept `verify` from
/// running: the same lints, which need no lock at a terminal.
const BY_HAND: &str = "Run `cargo xtask verify --fast` before you finish, and mend what it finds.";

/// Names what became of `verify` at a stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ran {
    /// It ran to its end, and printed these findings: none when clean.
    Judged(Vec<String>),
    /// A tool it needs failed, and nothing was judged; the text is each
    /// failed tool's own line, which ends with what to do.
    Failed(String),
    /// The lock kept it from running; the text says why, as a sentence.
    Locked(String),
}

/// Returns what the agent is told: every finding once, nothing when clean,
/// and that `verify` did not run when it did not, with what to do about it.
#[must_use]
pub fn decide(ran: &Ran) -> Reply {
    match ran {
        Ran::Judged(findings) if findings.is_empty() => Reply::Silent,
        Ran::Judged(findings) => Reply::Findings(format!(
            "`cargo xtask verify --fast` found {} finding(s). Mend each one, then end the turn again:\n{}",
            findings.len(),
            findings.join("\n")
        )),
        Ran::Failed(lines) => Reply::Unjudged(format!(
            "`verify` did not run at this stop, and judged nothing: {lines}"
        )),
        Ran::Locked(why) => Reply::Unjudged(format!(
            "`verify` did not run at this stop. {why} {BY_HAND}"
        )),
    }
}

/// Answers a stop: nothing when the turn already went on once, else what
/// [`decide`] makes of the run, and, where the run found nothing, what the
/// branch still owes ([`landing::answer`]).
#[must_use]
pub fn answer(turn: Turn, system: &dyn System) -> Reply {
    match turn {
        Turn::Continued => Reply::Silent,
        Turn::First => first(system),
    }
}

/// Answers a stop of a turn that no stop sent on yet.
fn first(system: &dyn System) -> Reply {
    let mut context = match Context::load(system) {
        Ok(context) => context,
        Err(failed) => return decide(&Ran::Failed(failed.to_string())),
    };
    match decide(&run(&mut context, system)) {
        Reply::Silent => landing::answer(&context, system),
        told @ (Reply::Findings(_)
        | Reply::Unjudged(_)
        | Reply::Asked(_)
        | Reply::Refused(_)
        | Reply::Rules(_)) => told,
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
        |cache| cache.join("ordy").join("stop.lock"),
    )
}

/// Runs the lints over what the change touches, as `verify --fast` does,
/// under the lock.
fn run(context: &mut Context, system: &dyn System) -> Ran {
    let file = lock_file(context, system);
    let _held = match system.lock(&file, LOCK_WAIT) {
        Ok(Some(held)) => held,
        Ok(None) => {
            return Ran::Locked(format!(
                "Another run of `verify` held the lock `{}` for {} s.",
                file.display(),
                LOCK_WAIT.as_secs()
            ));
        }
        Err(why) => {
            return Ran::Locked(format!(
                "The lock `{}` could not be taken: {why}.",
                file.display()
            ));
        }
    };
    if let Err(failed) = context.measure(system, &Base::Default) {
        return Ran::Failed(failed.to_string());
    }
    let graph = stages::graph::Graph::read(context, system);
    let stages = stages::standard(&graph);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = crate::verify(
        &stages,
        Scope::Lints,
        Format::Text,
        context,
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
        // `Unanswered` is the exit of `cargo xtask semantic` alone: `verify`
        // never gives it, and here it would be a run that did not judge.
        Exit::ToolFailed | Exit::Unanswered => {
            let failed: Vec<String> = lines(&err)
                .into_iter()
                .filter(|line| line.starts_with("tool `"))
                .collect();
            Ran::Failed(failed.join(" "))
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

    /// A run that the lock kept from happening is told with why and with the
    /// command to run by hand; a run whose tool failed, with that tool's own
    /// line and no command that would fail the same way.
    ///
    /// Scenario: `verify` kept from running by the lock, for a stated reason;
    /// then `verify` with one failed tool, whose line ends with its own fix.
    ///
    /// Expected behavior:
    /// - the first answer says that `verify` did not run, gives the reason,
    ///   and names `cargo xtask verify --fast`;
    /// - the second says that `verify` did not run and judged nothing, and
    ///   carries the failed tool's line alone.
    #[test]
    fn a_run_that_did_not_happen_is_told_with_why() {
        assert_eq!(
            decide(&Ran::Locked("The lock was held.".to_owned())),
            Reply::Unjudged(
                "`verify` did not run at this stop. The lock was held. Run `cargo xtask verify --fast` before you finish, and mend what it finds."
                    .to_owned()
            )
        );
        assert_eq!(
            decide(&Ran::Failed(
                "tool `uv` failed: It is missing. — fix: Install `uv`.".to_owned()
            )),
            Reply::Unjudged(
                "`verify` did not run at this stop, and judged nothing: tool `uv` failed: It is missing. — fix: Install `uv`."
                    .to_owned()
            )
        );
    }
}
