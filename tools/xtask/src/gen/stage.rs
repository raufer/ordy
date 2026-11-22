// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` of `verify`: a change that touches the folder of a
//! generator that judges one ([`Generator::judges`]) is judged against the
//! base's folder, by that generator itself, so that a break written into the
//! sources and the committed file alike is `OUT-003`, wherever the file
//! stands.
//!
//! The stage reads every file of the folder at the base from git, writes
//! each under the target directory, and runs the generator as `gen` does,
//! with `--against <the base's folder> <the folder>`. The generator pairs
//! the schemas of the two folders by the format that each states, its
//! `$id`, wherever it stands, and each `break` line that it prints is
//! `OUT-003` at the file, with the generator's mend: a format of the base
//! that the change no longer publishes is one too, at the base's file; a
//! format that only the change publishes, as a next version beside the one
//! before, is held to no base. A generator that does not build judges
//! nothing, and is a failed tool beside the compiler's findings.
//!
//! The crate that holds the schemas is run as any program of the workspace
//! is, so that the tool depends on nothing of it. Where no base is known,
//! as outside a git repository, and where the base holds no file in the
//! folder, the stage judges nothing.

use crate::base;
use crate::changed::Change;
use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::r#gen::report;
use crate::r#gen::{GENERATORS, Generator};
use crate::stage::{Decision, Kind, Stage};
use crate::system::System;

/// What this stage reads from git, as a failure of git names it.
const READING: &str = "the base's committed schemas";

/// The stage that judges a change to a committed schema against its base.
#[derive(Clone, Copy, Debug)]
pub struct Schemas;

impl Stage for Schemas {
    fn name(&self) -> &'static str {
        "schemas"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        if judged(GENERATORS).any(|(_, folder)| context.change.touches(folder)) {
            Decision::Run
        } else {
            Decision::Skip(context.change.untouched("no committed schema"))
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        run(GENERATORS, context, system)
    }
}

/// Returns each generator of `generators` that judges a folder, with it.
fn judged(generators: &[Generator]) -> impl Iterator<Item = (&Generator, &'static str)> {
    generators
        .iter()
        .filter_map(|generator| generator.judges.map(|folder| (generator, folder)))
}

/// Judges each folder of each generator of `generators` that judges one,
/// where the change touches it, against the base's folder.
#[must_use]
pub fn run(generators: &[Generator], context: &Context, system: &dyn System) -> Outcome {
    let Change::Known { from, paths, .. } = context.against() else {
        return Outcome::default();
    };
    let mut outcome = Outcome::default();
    for (generator, folder) in judged(generators) {
        if paths.iter().any(|changed| changed.path.starts_with(folder)) {
            outcome.absorb(judge(
                generator,
                generators,
                (folder, from),
                context,
                system,
            ));
        }
    }
    outcome.settle();
    outcome
}

/// Judges one folder, `(folder, the commit measured from)`, by `generator`
/// among `generators`, against the base's copy of it.
fn judge(
    generator: &Generator,
    generators: &[Generator],
    (folder, from): (&str, &str),
    context: &Context,
    system: &dyn System,
) -> Outcome {
    let held =
        match base::files(system, &context.root, from, &[folder], READING).and_then(|files| {
            let files: Vec<&str> = files.iter().map(String::as_str).collect();
            base::texts(system, &context.root, from, &files, READING)
        }) {
            Ok(held) => held,
            Err(failed) => return Outcome::failed(failed),
        };
    if held.is_empty() {
        return Outcome::default();
    }
    let shown = folder.trim_end_matches('/');
    let copy = context.scratch("schemas").join("base").join(shown);
    let written = system.remove_folder(&copy).and_then(|()| {
        held.iter().try_for_each(|(path, text)| {
            system.write(&context.scratch("schemas").join("base").join(path), text)
        })
    });
    if let Err(why) = written {
        return Outcome::failed(ToolFailure::new(
            "xtask",
            &format!(
                "The base's copy of `{shown}` cannot be written to `{}`: {why}",
                copy.display()
            ),
            "Make the target directory writable, and run `cargo xtask verify` again.",
        ));
    }
    let copy = copy.to_string_lossy();
    let invocation = generator.invocation(context, &["--against", &copy, shown]);
    let output = match generator.tool().launch(system, &invocation) {
        Ok(output) => output,
        Err(failed) => return failed,
    };
    let name = generator.name(generators);
    let mut judged = report::outcome(generator, &name, context, &invocation, &output).0;
    if unbuilt(&output.stdout) {
        judged.absorb(Outcome::failed(ToolFailure::new(
            &name,
            &format!(
                "The generator `{name}` could not be built, so nothing under `{shown}` was judged against the base"
            ),
            "Mend what the compiler's findings name, and run `cargo xtask verify` again.",
        )));
    }
    judged
}

/// Returns whether cargo's messages in `stdout` say that the build failed,
/// so that the generator never ran.
fn unbuilt(stdout: &str) -> bool {
    // The generator's own lines are no JSON, and are passed over here.
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .any(|message| {
            message.get("reason").and_then(serde_json::Value::as_str) == Some("build-finished")
                && message.get("success").and_then(serde_json::Value::as_bool) == Some(false)
        })
}
