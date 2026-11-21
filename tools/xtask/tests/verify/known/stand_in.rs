// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stage that stands in for those whose findings `known.toml` may hold,
//! which a later change brings: the list and its wrapper are proved on it.
//!
//! It reads each file of the folder `planted/` at the repository's root, and
//! reports two lints in the two forms a row may have. `STRUCT-001`, a lint of
//! sizes: a file that holds more than twenty lines. `TEST-017`, any other lint:
//! a line that reads `fn <name>() {}` under a line `#[test]`. The wording of
//! both findings is the stand-in's own.
//!
//! As a stage reads what the change affects, it runs, and reads its folder,
//! only when the change touches the folder or is unknown: so the wrapper is
//! what runs it, over everything, for a change to the list alone.

use std::io::Write;

use xtask::changed::{self, Base, Change};
use xtask::context::Context;
use xtask::finding::{Exit, Finding, Outcome, relative};
use xtask::known::Known;
use xtask::known::list::{Covers, Producer};
use xtask::known::listed::listed;
use xtask::render::Format;
use xtask::stage::{Decision, Kind, Scope, Stage};
use xtask::stages::graph::Graph;
use xtask::system::System;

/// The folder that the stand-in reads, from the repository's root.
const FOLDER: &str = "planted";

/// What a changed path starts with when the change touches the folder.
const TOUCHED: &str = "planted/";

/// How many lines the stand-in admits in a file.
const LINES: usize = 20;

/// The roster that names the stand-in alone.
pub(crate) const ROSTER: [Producer; 1] = [Producer {
    stage: "stand-in",
    lints: &["STRUCT-001", "TEST-017"],
    sized: &["STRUCT-001"],
    covers: Covers::Workspace,
}];

/// The stage that stands in.
pub(crate) struct StandIn;

impl Stage for StandIn {
    fn name(&self) -> &'static str {
        "stand-in"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        if context.change.touches(TOUCHED) {
            Decision::Run
        } else {
            Decision::Skip(context.change.untouched("nothing under `planted/`"))
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let mut findings = Vec::new();
        if !context.change.touches(TOUCHED) {
            return Outcome::found(findings);
        }
        for path in system.list(&context.root.join(FOLDER)) {
            let Ok(text) = system.read(&path) else {
                continue;
            };
            let shown = relative(&path.to_string_lossy(), &context.root);
            let lines: Vec<&str> = text.lines().collect();
            if lines.len() > LINES {
                findings.push(Finding::new(
                    "STRUCT-001",
                    &shown,
                    u32::try_from(LINES + 1).unwrap_or(u32::MAX),
                    &format!(
                        "The file holds {} lines, and the stand-in admits {LINES}.",
                        lines.len()
                    ),
                    "Split the file.",
                ));
            }
            for (at, pair) in lines.windows(2).enumerate() {
                if let [above, line] = pair
                    && above.trim() == "#[test]"
                    && line.trim_end().ends_with("() {}")
                {
                    findings.push(Finding::new(
                        "TEST-017",
                        &shown,
                        u32::try_from(at + 2).unwrap_or(u32::MAX),
                        "The test asserts nothing.",
                        "Give the test an assertion.",
                    ));
                }
            }
        }
        Outcome::found(findings)
    }
}

/// Returns the stages of `verify`, with the stand-in wrapped by the list
/// among them and the list read with the stand-in's roster. The stand-in is
/// the one stage whose findings this list holds: the sizes, which the real
/// roster wraps and which produce `STRUCT-001` too, run here as they are.
pub(crate) fn stages(graph: &Graph) -> Vec<Box<dyn Stage>> {
    let mut stages: Vec<Box<dyn Stage>> = xtask::stages::standard(graph)
        .into_iter()
        .filter(|stage| stage.name() != "known")
        .map(|stage| -> Box<dyn Stage> {
            if stage.name() == "sizes" {
                Box::new(xtask::rules::size::Sizes)
            } else {
                stage
            }
        })
        .collect();
    stages.push(listed(Box::new(StandIn), &ROSTER));
    stages.push(Box::new(Known::new(&ROSTER)));
    stages
}

/// Names which run of `verify` the stand-in's stages stand in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    /// `verify --fast`: what the change affects.
    Changed,
    /// `verify --fast --all`: every stage over the whole workspace.
    All,
}

/// Runs `verify --fast` over the stages of [`stages`], with `--all` when
/// asked, and returns its exit; none when the repository or its change cannot
/// be read.
pub(crate) fn verify(
    system: &dyn System,
    asked: Asked,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<Exit> {
    let mut context = Context::load(system).ok()?;
    context.change = changed::read(system, &context.root, &Base::Default).ok()?;
    if asked == Asked::All {
        // As `verify --all` does: the changed set is unknown to the stages
        // that choose by it, and kept for those that judge it against its base.
        let whole = Change::Unknown("`--all` asks for every stage.".to_owned());
        context.measured = Some(std::mem::replace(&mut context.change, whole));
    }
    let graph = Graph::read(&context, system);
    Some(xtask::verify(
        &stages(&graph),
        Scope::Lints,
        Format::Text,
        &context,
        system,
        out,
        err,
    ))
}
