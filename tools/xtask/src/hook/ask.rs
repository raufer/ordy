// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads what the command line of `cargo xtask hook` asks: the event, and
//! the harness whose form the input and the reply take.

use crate::finding::ToolFailure;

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
