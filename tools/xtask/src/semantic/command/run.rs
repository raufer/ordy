// SPDX-License-Identifier: MIT OR Apache-2.0
//! Runs `cargo xtask semantic`: asks what the command line names, prints
//! what the run found, and returns its exit.

use std::io::Write;

use crate::changed::{self, Base};
use crate::context::Context;
use crate::finding::Exit;
use crate::render::{self, Format};
use crate::semantic::{calibrate, change};
use crate::system::System;

use super::{Judged, Mode};

/// Names what the command is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asking {
    /// Put each rule to the files that the change edited.
    Change,
    /// Put each rule to its labelled cases, `--calibrate`.
    Cases,
}

/// Runs `cargo xtask semantic`, prints what it found, and returns its exit.
pub fn command(
    asking: Asking,
    base: &Base,
    format: Format,
    context: &mut Context,
    system: &dyn System,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let (mode, judged) = match Mode::read(system) {
        Err(refused) => (Mode::Report, Judged::failed(refused)),
        Ok(mode) => match asking {
            Asking::Cases => (mode, calibrate::run(context, system)),
            Asking::Change => match changed::read(system, &context.root, base) {
                Err(refused) => (mode, Judged::failed(refused)),
                Ok(change) => {
                    context.change = change;
                    (mode, change::judge(context, system, mode))
                }
            },
        },
    };
    match print(&judged, format, out, err) {
        Ok(()) => judged.exit(mode),
        Err(_) => Exit::ToolFailed,
    }
}

/// Writes the findings to `out`, and the failed tools and the notes to `err`.
fn print(
    judged: &Judged,
    format: Format,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> std::io::Result<()> {
    for found in &judged.findings {
        writeln!(out, "{}", render::finding(found, format))?;
    }
    for failure in &judged.failures {
        writeln!(err, "{failure}")?;
    }
    for note in &judged.notes {
        writeln!(err, "note: {note}")?;
    }
    Ok(())
}
