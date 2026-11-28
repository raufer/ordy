// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hooks of a coding harness, as one command of the tool.
//!
//! `cargo xtask hook <event> --host <host>` reads the harness's input on
//! standard input, decides on the tool's own types ([`event`]), and prints
//! the harness's own reply; what differs between harnesses is one file of
//! translation each ([`claude`]).
//!
//! | Event | What it does |
//! |---|---|
//! | `stop` | runs `verify --fast` under a lock; findings go back once, and a second stop in a row ends the turn ([`stop`]); with nothing found, a branch other than `main` is asked once to commit, and then to ship ([`landing`]) |
//! | `shell` | refuses a whole tier, a skipped git hook, a push to `main`, a forced push, a pull request merged or approved, or a review dismissed, by hand, and a call of `gh` to one of those ends that it cannot read ([`shell`]) |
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

mod answer;
mod ask;
pub mod claude;
pub mod edit;
pub mod event;
mod git;
pub mod landing;
pub mod rules;
pub mod shell;
pub mod stop;
pub mod words;

#[cfg(test)]
mod tests;

pub use answer::answer;
pub use ask::{Ask, Host, Kind, parse};
