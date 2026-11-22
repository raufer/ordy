// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges a change to the repository with `cargo xtask verify`, writes every generated file with `cargo xtask gen`, and checks the pinned tools with `cargo xtask doctor`.
//!
//! The contract of the three commands:
//!
//! | Exit | Meaning |
//! |---|---|
//! | `0` | clean |
//! | `1` | findings on standard output, one a line: `[LINT-ID] path:line: what — fix: how` |
//! | `2` | a tool itself failed, and nothing was found; one line for each tool on standard error |
//!
//! A finding outranks a tool's failure: a run with both exits `1`, and prints
//! both. Notes go to standard error and move no exit code. The stages only
//! decide; [`run`] alone prints and exits.
//!
//! `verify` runs what the change affects and no more: the changed set comes
//! from [`changed`], what it affects in the workspace from [`affected`], and
//! each stage says whether it runs, with a note that says why when it does not.
//! The crates that depend on a changed one are CI's, and no stage compiles
//! them on the laptop. `verify --all` runs every stage over the whole
//! workspace, and keeps the change read against the base for the stages that
//! judge a change so, which read it through [`Context::against`].
//!
//! A stage is a [`stage::Stage`]. The stages that `verify` runs are the list
//! that [`stages::standard`] returns, and a later lint is one more entry there.
//! The generated files, their generators and `gen` are under `src/gen/`.
//! `cargo xtask hook` answers the hooks of a coding harness, by the same
//! exits and with a reply in the harness's own form: [`hook`].
//! What the workflow asks of the tool, the plan of a run, the tests that the
//! runner lists at the base and in the change, and the verdict of its one
//! required job, is [`ci`]. Every lint has a row of the one table, [`lints`],
//! which `cargo xtask explain` prints.
//!
//! `cargo xtask semantic` is no stage of `verify`: it asks a model, and its
//! contract, which adds exit `3` for a far side that does not answer, is
//! [`semantic`]'s.
//!
//! `cargo xtask release`, a maintainer's command, prepares a release:
//! [`changelog::release`].
//!
//! `cargo xtask land [--check] NUMBER` judges a pull request and lands it on
//! `main`, squashed at the head it judged, by the same exits: [`land`].

pub mod affected;
pub mod args;
pub mod base;
pub mod changed;
pub mod changelog;
pub mod ci;
pub mod context;
pub mod doctor;
pub mod finding;
pub mod r#gen;
pub mod hook;
pub mod junit;
pub mod known;
pub mod land;
pub mod lints;
pub mod map;
pub mod render;
pub mod rewrite;
pub mod rules;
pub mod semantic;
pub mod stage;
pub mod stages;
pub mod syntax;
pub mod system;
pub mod upstream;

use std::io::Write;

use crate::args::Command;
use crate::context::Context;
use crate::finding::{Exit, Outcome};
use crate::render::Format;
use crate::stage::{Scope, Stage};
use crate::system::System;

/// Runs the command that `args` names, prints what it found, and returns the
/// exit it earns.
pub fn run(args: &[String], system: &dyn System, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let command = match args::parse(args) {
        Ok(command) => command,
        Err(refused) => return finish(&Outcome::failed(refused), Format::Text, out, err),
    };
    if let Command::Hook(ask) = command {
        return hook::answer(ask, system, out, err);
    }
    if let Command::Ci(ask) = &command
        && !ask.reads_workspace()
    {
        return match ci::answer(ask, system) {
            Ok(printed) => print(&printed, out, err),
            Err(outcome) => finish(&outcome, Format::Text, out, err),
        };
    }
    if let Command::Explain { id } = &command {
        return explain(id, out, err);
    }
    let mut context = match Context::load(system) {
        Ok(context) => context,
        Err(failed) => return finish(&Outcome::failed(failed), Format::Text, out, err),
    };
    match command {
        Command::Verify {
            scope,
            format,
            base,
            all,
        } => {
            let measured = if all {
                context.measure_whole(system, &base)
            } else {
                context.measure(system, &base)
            };
            if let Err(refused) = measured {
                return finish(&Outcome::failed(refused), Format::Text, out, err);
            }
            if all {
                whole(&mut context);
            }
            let graph = stages::graph::Graph::read(&context, system);
            let stages = stages::standard(&graph);
            verify(&stages, scope, format, &context, system, out, err)
        }
        Command::Gen { mode, format } => {
            let started = system.now();
            let (outcome, ran) = r#gen::command::run(r#gen::GENERATORS, &context, system, mode);
            let took = system.now().saturating_duration_since(started);
            if r#gen::command::notes(&ran, mode, took, err).is_err() {
                return Exit::ToolFailed;
            }
            finish(&outcome, format, out, err)
        }
        Command::Doctor { format } => {
            let (outcome, notes) = doctor::check(&context, system);
            if noted(&notes, err).is_err() {
                return Exit::ToolFailed;
            }
            finish(&outcome, format, out, err)
        }
        Command::Hook(ask) => hook::answer(ask, system, out, err),
        Command::Semantic {
            asking,
            base,
            format,
        } => semantic::command(asking, &base, format, &mut context, system, out, err),
        Command::Ci(ask) => match ci::lines(&ask, &context, system) {
            Ok(printed) => print(&printed, out, err),
            Err(outcome) => finish(&outcome, Format::Text, out, err),
        },
        Command::Release(ask) => match changelog::release::command::run(&ask, &context, system) {
            Ok(printed) => print(&printed, out, err),
            Err(outcome) => finish(&outcome, Format::Text, out, err),
        },
        Command::Explain { id } => explain(&id, out, err),
        Command::Land(ask) => landed(&ask, &context, system, out, err),
    }
}

/// Runs `land`, prints its notes and then what it found, and returns the
/// exit it earns.
fn landed(
    ask: &land::Ask,
    context: &Context,
    system: &dyn System,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let ran = land::command(ask, context, system);
    if noted(&ran.notes, err).is_err() {
        return Exit::ToolFailed;
    }
    match ran.printed {
        Ok(printed) => print(&printed, out, err),
        Err(outcome) => finish(&outcome, Format::Text, out, err),
    }
}

/// Writes each note to `err`, after `note: `.
fn noted(notes: &[String], err: &mut dyn Write) -> std::io::Result<()> {
    notes
        .iter()
        .try_for_each(|note| writeln!(err, "note: {note}"))
}

/// Prints the row of the lint `id`, or refuses an id that the table does
/// not hold: `explain` reads nothing of the repository.
fn explain(id: &str, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    match lints::explain::lines(id) {
        Ok(lines) => match lines.iter().try_for_each(|line| writeln!(out, "{line}")) {
            Ok(()) => Exit::Clean,
            Err(_) => Exit::ToolFailed,
        },
        Err(refused) => finish(&Outcome::failed(refused), Format::Text, out, err),
    }
}

/// Prints a command's lines, its one output, and on standard error its
/// notes and what it tells the service that runs the workflow, and returns
/// the exit it earns.
fn print(printed: &ci::Printed, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let written = printed
        .notes
        .iter()
        .try_for_each(|note| writeln!(err, "note: {note}"))
        .and_then(|()| {
            printed
                .commands
                .iter()
                .try_for_each(|command| writeln!(err, "{command}"))
        })
        .and_then(|()| {
            printed
                .lines
                .iter()
                .try_for_each(|line| writeln!(out, "{line}"))
        });
    match written {
        Ok(()) => Exit::Clean,
        Err(_) => Exit::ToolFailed,
    }
}

/// Makes every stage run over the whole workspace, as `--all` asks: the
/// change read against the base is kept for the stages that judge it so, and
/// the changed set is unknown to the rest.
fn whole(context: &mut Context) {
    let why = match &context.change {
        changed::Change::Unknown(why) => why.clone(),
        changed::Change::Known { base, from, paths } => format!(
            "`--all` asks for every stage over the whole workspace; the change against `{base}`, from `{from}`, holds {} path(s), which the stages that judge a change against its base read.",
            paths.len()
        ),
    };
    let measured = std::mem::replace(&mut context.change, changed::Change::Unknown(why));
    context.measured = Some(measured);
}

/// Runs `stages` as `verify` does, prints what they found and a note for each,
/// and returns the exit it earns. A file that does not parse and that the
/// compiler reported is the compiler's finding alone
/// ([`stages::format::yield_to_compiler`]).
pub fn verify(
    stages: &[Box<dyn Stage>],
    scope: Scope,
    format: Format,
    context: &Context,
    system: &dyn System,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let started = system.now();
    let mut report = stage::judge(stages, scope, context, system);
    crate::stages::format::yield_to_compiler(&mut report);
    let took = system.now().saturating_duration_since(started);
    if render::notes(&report.notes, &context.change, took, err).is_err() {
        return Exit::ToolFailed;
    }
    if let Some(note) = rewrite::note(stages, &report.notes, context, system)
        && writeln!(err, "note: {note}").is_err()
    {
        return Exit::ToolFailed;
    }
    finish(&report.outcome, format, out, err)
}

/// Prints an outcome and returns its exit; a stream that cannot be written is
/// this tool's own failure.
fn finish(outcome: &Outcome, format: Format, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    match render::outcome(outcome, format, out, err) {
        Ok(()) => outcome.exit(),
        Err(_) => Exit::ToolFailed,
    }
}

#[cfg(test)]
mod tests {
    use super::whole;
    use crate::changed::{Change, Changed};
    use crate::context::Context;

    const METADATA: &str = r#"{"packages":[{"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml"}],
        "workspace_root":"/r","target_directory":"/r/target","version":1}"#;

    /// `--all` hides the changed set from the stages that choose by it, and
    /// keeps it for the stages that judge a change against its base.
    ///
    /// Scenario: one document changed against `main`, and `--all` is asked.
    ///
    /// Expected behavior:
    /// - before `--all`, a stage that judges the change against its base
    ///   reads the changed set itself;
    /// - after it, the changed set is unknown, in a sentence that names
    ///   `--all`, the base, the commit and the count of paths;
    /// - the stage that judges the change against its base still reads the
    ///   change against `main`, with its one path.
    #[test]
    fn all_makes_the_changed_set_unknown_and_keeps_the_change_against_the_base() {
        let mut context = Context::from_metadata(METADATA, "cargo").expect("the metadata is whole");
        let measured = Change::Known {
            base: "main".to_owned(),
            from: "0123456789ab".to_owned(),
            paths: vec![Changed {
                path: "README.md".to_owned(),
                deleted: false,
            }],
        };
        context.change = measured.clone();
        assert_eq!(context.against(), &measured);

        whole(&mut context);

        assert_eq!(
            context.change,
            Change::Unknown(
                "`--all` asks for every stage over the whole workspace; the change against `main`, from `0123456789ab`, holds 1 path(s), which the stages that judge a change against its base read."
                    .to_owned()
            )
        );
        assert_eq!(context.against(), &measured);
    }

    /// `--all` keeps why a changed set that cannot be read is unknown.
    ///
    /// Scenario: the changed set is unknown, as outside a git repository,
    /// and `--all` is asked.
    ///
    /// Expected behavior:
    /// - the changed set stays unknown, for the same reason;
    /// - a stage that judges the change against its base reads that it is
    ///   unknown, with that reason.
    #[test]
    fn all_keeps_why_an_unknown_changed_set_is_unknown() {
        let mut context = Context::from_metadata(METADATA, "cargo").expect("the metadata is whole");
        let unknown = Change::Unknown("`/r` is not in a git repository.".to_owned());
        context.change = unknown.clone();

        whole(&mut context);

        assert_eq!(context.change, unknown);
        assert_eq!(context.against(), &unknown);
    }
}
