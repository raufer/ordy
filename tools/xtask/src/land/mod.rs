// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges a pull request and lands it on `main`, squashed at the head that was judged: `cargo xtask land`.
//!
//! `cargo xtask land --check <number>` judges and merges nothing, and
//! `cargo xtask land <number>` judges and then merges what nothing holds.
//! The verdict is one value, which [`judge::verdict`] gives from what
//! GitHub answers ([`github::read`]); only `land` without `--check` carries
//! it out, by one squash that names the head that was judged
//! ([`github::squash`]), so that a push between the reading and the merge
//! lands nothing. GitHub is reached through the program `gh` alone, on the
//! one [`System`], under whatever token the environment gives it: `land`
//! mints no token and reads no key.
//!
//! The judge is `main`'s: `land` runs only as the build of a checkout
//! whose code is `main`'s tip, and reads the check and the code owners at
//! that tip from git, never from the working tree ([`checkout`]), so that
//! no branch judges itself.
//!
//! The exits are the tool's: `0` landed, or with `--check` may land, with
//! the squashed commit's message on standard output; `1` held, each reason
//! a finding of [`LINT`] on standard output, in the order below; `2` a tool
//! failed.
//!
//! What holds a pull request, each a reason of its own, and what is read of
//! GitHub's answers for it:
//!
//! | Reason | Read |
//! |---|---|
//! | 1. it is not open, is a draft, or is to merge into another branch than `main` | `state`, `merged`, `draft` and `base.ref` of the pull request; one that is not open is held by that alone |
//! | 2. its head is not the commit that was judged | `head.sha`; the list of its commits ends at that head, and holds as many as the pull request counts |
//! | 3. the check of `.github/rules.toml` at `main`'s tip did not succeed on that head, by that file's app | the head's check suites of that app alone, filtered on GitHub's side so that no other app's suite is read, and among them the check run of that name with the highest `databaseId`: `COMPLETED` and `SUCCESS` |
//! | 4. the branch does not hold `main`'s tip | `behindBy` of `main` compared with the head |
//! | 5. the description's `## Review` holds no record line, or a line whose findings are not all answered | [`review`], from the form that `REVIEW.md` gives |
//! | 6. a review thread is unresolved | `isResolved` of every thread |
//! | 7. a held path changes, and the code owner did not approve the head | [`held`] |
//! | 8. the title is no conventional one, `type(scope): summary` | [`title`] |
//! | 9. the description's `## Task` holds no text, which is the squashed commit's body | the description's section, as [`description`] reads it |
//! | 10. git's own parser reads from the squashed commit's message other trailers than those that `land` wrote | the message, read back by `git interpret-trailers --parse` ([`github::read_back`]) |
//!
//! Where GitHub does not give what a reason needs: the list of the changed
//! files is not read at a commit, so a push while `--check` reads can mix
//! two heads, and the merge, which names the head, then refuses; GitHub
//! lists at most 250 commits and 3,000 files of a pull request, and a pull
//! request beyond either is held, since what is not listed cannot be read;
//! the merge names the head and not `main`'s tip, so a commit that reaches
//! `main` in the seconds between the reading and the merge is not in the
//! branch; and no endpoint says who owns a path ([`held`]).
//!
//! The squashed commit's message is [`message::composed`]: the title and
//! ` (#<number>)`, then the text of the description's `## Task`, then each
//! `Test-Change`, `Known-Finding` and `Guides-Ack` trailer of the branch's
//! own commits, merges excluded, once, then each distinct `Co-Authored-By`
//! line of those commits, and nothing else. The trailers are read by git's
//! own parser, from the messages written under the target directory.
//!
//! What `land` does not do: it starts no workflow, waits for nothing (the
//! caller waits for CI and runs `land` again), opens no pull request,
//! approves nothing, updates or rewrites no branch, and takes no option
//! that weakens a reason.

pub mod answers;
pub mod checkout;
pub mod description;
pub mod github;
pub mod held;
pub mod judge;
pub mod message;
pub mod review;
pub mod title;

#[cfg(test)]
mod tests;

use crate::args::refused;
use crate::ci::Printed;
use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::system::System;

use self::judge::Verdict;

/// The id of every finding of `land`: one reason that holds the pull request.
pub const LINT: &str = "land";

/// The instruction that every refused command line of `land` gets.
const USAGE: &str = "Run `cargo xtask land --check <number>` to judge a pull request, or `cargo xtask land <number>` to judge it and land it.";

/// Names what `land` does with its verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Judges, and merges nothing.
    Check,
    /// Judges, and merges what nothing holds.
    Land,
}

/// Holds what the command line of `land` asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The pull request's number.
    pub number: u64,
    /// Whether it is landed or only judged.
    pub mode: Mode,
}

/// Reads the arguments that follow `cargo xtask land`: one number, and
/// `--check` at most once, in either order.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `xtask` that names the word it cannot read.
pub fn parse(rest: &[String]) -> Result<Ask, ToolFailure> {
    let mut number = None;
    let mut mode = Mode::Land;
    for word in rest {
        match (word.as_str(), number) {
            ("--check", _) if mode == Mode::Check => {
                return Err(refused("`--check` is given twice.", USAGE));
            }
            ("--check", _) => mode = Mode::Check,
            (given, None) if !given.starts_with('-') => {
                number = Some(numbered(given)?);
            }
            (given, Some(first)) if !given.starts_with('-') => {
                return Err(refused(
                    &format!("`land` takes one pull request, and `{given}` follows `{first}`."),
                    USAGE,
                ));
            }
            (other, _) => {
                return Err(refused(
                    &format!("`land` takes no argument `{other}`."),
                    USAGE,
                ));
            }
        }
    }
    let Some(number) = number else {
        return Err(refused("`land` is given no pull request.", USAGE));
    };
    Ok(Ask { number, mode })
}

/// Reads a pull request's number: digits alone, and not zero.
fn numbered(word: &str) -> Result<u64, ToolFailure> {
    let digits = !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit());
    match word.parse::<u64>() {
        Ok(number) if digits && number > 0 => Ok(number),
        Ok(_) | Err(_) => Err(refused(
            &format!("`{word}` is no pull request's number."),
            USAGE,
        )),
    }
}

/// Holds what a run of `land` prints: its notes, and then its lines or the
/// outcome that stopped it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// The notes, on standard error, each after `note: `, whatever the end.
    pub notes: Vec<String>,
    /// What it prints, or the outcome to print instead: each reason that
    /// holds the pull request, in order, or the failure that stopped it.
    pub printed: Result<Printed, Outcome>,
}

/// Judges the pull request that `ask` names and, when it asks to land and
/// nothing holds it, merges it; returns what to print.
#[must_use]
pub fn command(ask: &Ask, context: &Context, system: &dyn System) -> Ran {
    let scratch = context.scratch("land").join(ask.number.to_string());
    let read = checkout::built_here(system, context)
        .and_then(|()| github::read(system, &context.root, &scratch, ask.number));
    let answers = match read {
        Ok(answers) => answers,
        Err(failed) => {
            return Ran {
                notes: Vec::new(),
                printed: Err(Outcome::failed(failed)),
            };
        }
    };
    let notes = held::unheaded(&answers.reviews);
    let pull = &answers.pull;
    let message = message::composed(&pull.title, ask.number, &pull.body, &answers.trailers);
    let printed = github::read_back(system, &context.root, &scratch, &message)
        .map_err(Outcome::failed)
        .and_then(|read| match judge::verdict(&answers, &message, &read) {
            Verdict::Lands { head, message } => applied(ask, context, system, &head, &message),
            Verdict::Held(findings) => Err(Outcome::found(findings)),
        });
    Ran { notes, printed }
}

/// Carries out a verdict that lands `message` at `head`: merges it, or with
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
