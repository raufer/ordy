// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask hook <event> --host <host>`: the logic of every hook that a
//! coding harness calls, as one command.
//!
//! It reads the harness's input on
//! standard input, decides on the tool's own types ([`event`]), and prints
//! the harness's own reply; what differs between harnesses is one file of
//! translation each ([`claude`]).
//!
//! | Event | What it does |
//! |---|---|
//! | `stop` | runs `verify --fast` under a lock; findings go back once, and a second stop in a row ends the turn ([`stop`]) |
//! | `shell` | refuses a whole tier, a skipped git hook, a push to `main` and a forced push ([`shell`]) |
//! | `edit` | in a session that can show no prompt, refuses a write to a file that judges a change ([`edit`]) |
//! | `start` | restates the rules that the changed files are due ([`rules`]) |
//!
//! A hook that judges fails open and says so: a stop whose `verify` did not
//! run tells the agent why, the turn goes on once, and the next stop ends
//! it. A guard fails closed: a call that `shell` or `edit` cannot read is
//! refused. The program exits 0 once it has answered, 2 when its own command
//! line is refused.
//!
//! The harness never starts this command through cargo: a shim calls the
//! built program, and answers by itself a call that no decision here could
//! refuse ([`shell::judged`]). The guards read a call's text and the path it
//! names: a file that a shell command writes is not held by `edit`.

pub mod claude;
pub mod edit;
pub mod event;
pub mod rules;
pub mod shell;
pub mod stop;
pub mod words;

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::changed::{self, Base, Change};
use crate::finding::{Exit, ToolFailure, relative};
use crate::hook::event::{Event, Reply};
use crate::system::{Invocation, System};

/// Names the hook that is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The agent is about to end its turn.
    Stop,
    /// The agent is about to run a shell command.
    Shell,
    /// The agent is about to write a file.
    Edit,
    /// A session starts, or goes on after its context was compacted.
    Start,
}

/// Names the harness whose form the input and the reply take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    /// Claude Code.
    Claude,
}

/// Names what `cargo xtask hook` is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The hook.
    pub kind: Kind,
    /// The harness.
    pub host: Host,
}

/// The instruction that every refused `hook` command line gets.
const USAGE: &str = "Run `cargo xtask hook stop|shell|edit|start --host claude`, with the harness's input on standard input.";

/// Reads the arguments that follow `cargo xtask hook`.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `xtask` that names what it cannot read.
pub fn parse(args: &[String]) -> Result<Ask, ToolFailure> {
    let refused = |message: &str| ToolFailure::new("xtask", message, USAGE);
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (kind, host) = match words.as_slice() {
        [kind, "--host", host] => (*kind, *host),
        [] => return Err(refused("`hook` is given no event.")),
        [_] | [_, "--host"] => return Err(refused("`hook` is given no `--host`.")),
        [_, other, ..] => {
            return Err(refused(&format!("`hook` takes no argument `{other}`.")));
        }
    };
    let kind = match kind {
        "stop" => Kind::Stop,
        "shell" => Kind::Shell,
        "edit" => Kind::Edit,
        "start" => Kind::Start,
        other => return Err(refused(&format!("`hook {other}` names no event."))),
    };
    let host = match host {
        "claude" => Host::Claude,
        other => return Err(refused(&format!("`--host {other}` names no harness."))),
    };
    Ok(Ask { kind, host })
}

/// Answers the hook: reads the harness's input, decides, and prints the
/// harness's reply. An input that cannot be read is refused by a guard, and
/// judged by nothing else, with a note.
pub fn answer(ask: Ask, system: &dyn System, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let read = system
        .input()
        .map_err(|why| format!("standard input cannot be read ({why})"))
        .and_then(|input| match ask.host {
            Host::Claude => claude::read(ask.kind, &input),
        });
    let reply = match read {
        Ok(event) => decide(event, system),
        Err(why) => match ask.kind {
            Kind::Shell | Kind::Edit => Reply::Refused(format!(
                "The guard could not read the call that the harness gave it: {why}. A call that it cannot read is refused. Make the call again; if it is refused again, run `cargo xtask hook shell --host claude` with the call on standard input, and report what it prints."
            )),
            Kind::Stop | Kind::Start => {
                if writeln!(err, "note: the hook judged nothing: {why}.").is_err() {
                    return Exit::ToolFailed;
                }
                Reply::Silent
            }
        },
    };
    let spelled = match ask.host {
        Host::Claude => claude::spell(&reply),
    };
    match spelled.map(|line| writeln!(out, "{line}")) {
        Some(Err(_)) => Exit::ToolFailed,
        Some(Ok(())) | None => Exit::Clean,
    }
}

/// Decides on the tool's own event, reading of the machine what the decision
/// needs: the branch checked out for a push that names none, and where a
/// file's path leads.
fn decide(event: Event, system: &dyn System) -> Reply {
    match event {
        Event::Stop { turn } => stop::answer(turn, system),
        Event::Shell { command } => {
            let refusal = match shell::judge(&command, None) {
                Some(shell::Refusal::PushUnnamed) => {
                    let branch = git(system, &["symbolic-ref", "--quiet", "--short", "HEAD"]);
                    shell::judge(&command, branch.as_deref())
                }
                other => other,
            };
            refusal.map_or(Reply::Silent, |refusal| Reply::Refused(refusal.says()))
        }
        Event::Edit { path, session } => written(&path, session, system),
        Event::Start => restated(system).map_or(Reply::Silent, Reply::Rules),
    }
}

/// Decides on a write: the file's path is followed to where it leads, and
/// taken from the root of the checkout, before it is held to the list. A
/// path or a root that cannot be found is refused where nobody is asked.
fn written(path: &str, session: event::Session, system: &dyn System) -> Reply {
    let placed = root(system)
        .ok_or_else(|| "the root of the repository could not be found".to_owned())
        .and_then(|root| Ok((system.canonical(&root)?, system.canonical(Path::new(path))?)));
    match (placed, session) {
        (Ok((root, file)), session) => {
            let from_root = relative(&file.to_string_lossy(), &root);
            edit::decide(&from_root, session).map_or(Reply::Silent, Reply::Refused)
        }
        (Err(_), event::Session::Attended) => Reply::Silent,
        (Err(why), event::Session::Unattended) => Reply::Refused(format!(
            "The guard could not tell whether `{path}` is one of the files that judge a change ({why}), and this session runs in a mode that can show nobody a prompt. Make this change in a session that a person attends."
        )),
    }
}

/// The rules that the changed files of the checkout are due, if any.
fn restated(system: &dyn System) -> Option<String> {
    let root = root(system)?;
    let paths: Vec<String> = match changed::read(system, &root, &Base::Default) {
        Ok(Change::Known { paths, .. }) => paths.into_iter().map(|changed| changed.path).collect(),
        Ok(Change::Unknown(_)) | Err(_) => return None,
    };
    rules::restate(&rules::due(&paths, &root, system), rules::ALLOWANCE)
}

/// The root of the checkout that the current directory is in.
fn root(system: &dyn System) -> Option<PathBuf> {
    git(system, &["rev-parse", "--show-toplevel"]).map(PathBuf::from)
}

/// What a git command printed, when it ran, succeeded and printed anything.
fn git(system: &dyn System, args: &[&str]) -> Option<String> {
    let output = system
        .run(&Invocation::new("git", args, Path::new(".")))
        .ok()?;
    let printed = output.stdout.trim();
    (output.succeeded() && !printed.is_empty()).then(|| printed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{Ask, Host, Kind, parse};

    /// The words of a command line, cut at blanks.
    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    /// The command line names one of four events and the one harness.
    ///
    /// Scenario: each event with `--host claude`; then seven lines that are
    /// refused: no event; no host, without the flag and with it; a host of
    /// another name; an event of another name; and one more word, before the
    /// host and after it.
    ///
    /// Expected behavior:
    /// - each of the four events is read, for Claude Code;
    /// - each of the other seven lines is refused, in a sentence that names
    ///   what is wrong, with the hook's usage as its fix, whole.
    #[test]
    fn the_command_line_names_an_event_and_a_harness() {
        for (word, kind) in [
            ("stop", Kind::Stop),
            ("shell", Kind::Shell),
            ("edit", Kind::Edit),
            ("start", Kind::Start),
        ] {
            assert_eq!(
                parse(&words(&format!("{word} --host claude"))),
                Ok(Ask {
                    kind,
                    host: Host::Claude
                })
            );
        }
        let usage = "Run `cargo xtask hook stop|shell|edit|start --host claude`, with the harness's input on standard input.";
        let refused = |line: &str| {
            let failure = parse(&words(line)).expect_err("the line is refused");
            assert_eq!(failure.fix, usage, "{line}");
            failure.message
        };
        assert_eq!(refused(""), "`hook` is given no event.");
        assert_eq!(refused("stop"), "`hook` is given no `--host`.");
        assert_eq!(refused("stop --host"), "`hook` is given no `--host`.");
        assert_eq!(
            refused("stop --host codex"),
            "`--host codex` names no harness."
        );
        assert_eq!(
            refused("merge --host claude"),
            "`hook merge` names no event."
        );
        assert_eq!(
            refused("stop --fast --host claude"),
            "`hook` takes no argument `--fast`."
        );
        assert_eq!(
            refused("stop --host claude now"),
            "`hook` takes no argument `--host`."
        );
    }
}
