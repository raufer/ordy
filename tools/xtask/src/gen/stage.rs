// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` of `verify`: a change that alters a committed file of
//! a generator that judges one ([`Generator::judges`]) is judged against
//! the base's file, by that generator itself, so that a break written into
//! the sources and the committed file alike is `OUT-003`.
//!
//! For each such file that the change alters and the base holds, the stage
//! reads the base's text from git, writes it under the target directory,
//! and runs the generator as `gen` does, with `--against <the base's copy>
//! <the file>`; each `break` line that it prints is `OUT-003` at the file,
//! with the generator's mend. A file that the change adds, as a format's
//! next version beside the one before, is held to no base; a file that it
//! removes is the changelog's to answer for.
//!
//! The crate that holds the schemas is run as any program of the workspace
//! is, so that the tool depends on nothing of it. Where no base is known,
//! as outside a git repository, the stage judges nothing.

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

/// Judges each file that the change alters under the folder of each
/// generator of `generators` that judges one, against the base's file.
#[must_use]
pub fn run(generators: &[Generator], context: &Context, system: &dyn System) -> Outcome {
    let Change::Known { from, paths, .. } = context.against() else {
        return Outcome::default();
    };
    let mut outcome = Outcome::default();
    for (generator, folder) in judged(generators) {
        let altered: Vec<&str> = paths
            .iter()
            .filter(|changed| !changed.deleted && changed.path.starts_with(folder))
            .map(|changed| changed.path.as_str())
            .collect();
        if altered.is_empty() {
            continue;
        }
        let held = match base::texts(system, &context.root, from, &altered, READING) {
            Ok(held) => held,
            Err(failed) => return Outcome::failed(failed),
        };
        for (path, text) in held {
            outcome.absorb(judge(
                generator,
                generators,
                context,
                system,
                (&path, &text),
            ));
        }
    }
    outcome.settle();
    outcome
}

/// Judges one file, `(path, base's text)`, by `generator` among `generators`.
fn judge(
    generator: &Generator,
    generators: &[Generator],
    context: &Context,
    system: &dyn System,
    (path, text): (&str, &str),
) -> Outcome {
    let copy = context.scratch("schemas").join("base").join(path);
    if let Err(why) = system.write(&copy, text) {
        return Outcome::failed(ToolFailure::new(
            "xtask",
            &format!(
                "The base's copy of `{path}` cannot be written to `{}`: {why}",
                copy.display()
            ),
            "Make the target directory writable, and run `cargo xtask verify` again.",
        ));
    }
    let copy = copy.to_string_lossy();
    let invocation = generator.invocation(context, &["--against", &copy, path]);
    match generator.tool().launch(system, &invocation) {
        Ok(output) => {
            let name = generator.name(generators);
            report::outcome(generator, &name, context, &invocation, &output).0
        }
        Err(failed) => failed,
    }
}
