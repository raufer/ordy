// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask hook`, end to end: each recorded input of the harness on
//! standard input, and the reply that it owes on standard output.
//!
//! `../cases/hook/` holds the inputs in the form that Claude Code documents
//! for each event, and the replies written from what `tools/xtask/src/hook/`
//! states: a file is cut at each line that opens with `=== `, and the word
//! after it names the part, as `case.rs` reads it. `calls.rs` and
//! `stop.rs` replay them on the fake machine, and `landing.rs` replays the
//! stop on a branch, where git answers as `landing.txt` records it.
//! `shim.rs` runs the shim
//! itself under `sh`, with stand-ins for git and for the program in a
//! folder that each test makes and removes; `machine.rs` holds what the
//! machine itself does for a hook; `table.rs` holds the harness's table;
//! `prescribed.rs` gives the guard each command that the skill `shipping`
//! prescribes.

mod calls;
mod case;
mod landing;
mod machine;
mod prescribed;
mod shim;
mod stop;
mod table;

pub(crate) use case::{EDIT, SHELL, START, STOP, calls, part, parts};
