// SPDX-License-Identifier: MIT OR Apache-2.0
//! Runs `land`: judges the pull request that the command line names and,
//! when it is asked to land and nothing holds it, merges it.

use crate::ci::Printed;
use crate::context::Context;
use crate::finding::Outcome;
use crate::system::System;

use super::judge::Answer;
use super::{Ask, Mode, checkout, github, judge, message};

/// Judges the pull request that `ask` names and, when it asks to land and
/// nothing holds it, merges it; returns what to print, or the outcome to
/// print instead: each reason that holds the pull request, in order, or
/// the failure that stopped it.
///
/// # Errors
///
/// Returns that outcome.
pub fn command(ask: &Ask, context: &Context, system: &dyn System) -> Result<Printed, Outcome> {
    let scratch = context.scratch("land").join(ask.number.to_string());
    let answers = checkout::built_here(system, context)
        .and_then(|()| github::read(system, &context.root, &scratch, ask.number))
        .map_err(Outcome::failed)?;
    let pull = &answers.pull;
    let message = message::composed(&pull.title, ask.number, &pull.body, &answers.trailers);
    let read =
        github::read_back(system, &context.root, &scratch, &message).map_err(Outcome::failed)?;
    match judge::answer(&answers, &message, &read) {
        Answer::Lands { head, message } => applied(ask, context, system, &head, &message),
        Answer::Held(findings) => Err(Outcome::found(findings)),
    }
}

/// Carries out an answer that lands `message` at `head`: merges it, or with
/// `--check` says that it may land; returns what to print.
fn applied(
    ask: &Ask,
    context: &Context,
    system: &dyn System,
    head: &str,
    message: &message::Message,
) -> Result<Printed, Outcome> {
    let short: String = head.chars().take(10).collect();
    let note = match ask.mode {
        Mode::Check => format!(
            "pull request {} may land at its head `{short}`: `cargo xtask land {}` squashes it onto `main` with the message on standard output.",
            ask.number, ask.number
        ),
        Mode::Land => {
            let landed = github::squash(system, &context.root, ask.number, head, message)
                .map_err(Outcome::failed)?;
            let landed: String = landed.chars().take(10).collect();
            format!(
                "pull request {} landed at its head `{short}`, as the commit `{landed}` on `main`.",
                ask.number
            )
        }
    };
    Ok(Printed {
        lines: message.lines(),
        notes: vec![note],
        commands: Vec::new(),
    })
}
