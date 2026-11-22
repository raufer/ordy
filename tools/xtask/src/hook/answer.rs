// SPDX-License-Identifier: MIT OR Apache-2.0
//! Answers a hook: reads the harness's input, decides on the tool's own
//! event, and prints the harness's reply.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::changed::{self, Base, Change};
use crate::finding::{Exit, relative};
use crate::hook::event::{self, Event, Reply};
use crate::hook::{Ask, Host, Kind, claude, edit, rules, shell, stop};
use crate::system::{Invocation, System};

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
