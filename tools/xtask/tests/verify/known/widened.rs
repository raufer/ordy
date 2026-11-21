// SPDX-License-Identifier: MIT OR Apache-2.0
//! The wrapper of a listed stage, when the change holds the list itself: it
//! runs its stage over the whole workspace, and the stage still reads the
//! change against the base.

use xtask::changed::{Change, Changed};
use xtask::context::Context;
use xtask::finding::{Finding, Outcome};
use xtask::known::list::{Covers, Producer};
use xtask::known::listed::listed;
use xtask::stage::{Decision, Kind, Stage};
use xtask::system::System;

use crate::fake::Fake;

/// A stage that reports each path of the change against the base, as a
/// stage that judges a change reads it.
struct Reads;

impl Stage for Reads {
    fn name(&self) -> &'static str {
        "reads"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, _context: &Context) -> Decision {
        Decision::Run
    }

    fn run(&self, context: &Context, _system: &dyn System) -> Outcome {
        match context.against() {
            Change::Unknown(_) => Outcome::default(),
            Change::Known { paths, .. } => Outcome::found(
                paths
                    .iter()
                    .map(|changed| {
                        Finding::new(
                            "STRUCT-001",
                            &changed.path,
                            1,
                            "The file holds 501 lines.",
                            "Split the file.",
                        )
                    })
                    .collect(),
            ),
        }
    }
}

const ROSTER: [Producer; 1] = [Producer {
    stage: "reads",
    lints: &["STRUCT-001"],
    sized: &["STRUCT-001"],
    covers: Covers::Workspace,
}];

/// A wrapped stage still reads the change against the base when the change
/// holds the list itself.
///
/// Scenario: a change that touches `known.toml` and `a.rs`; a stage that
/// reports each path of the change against the base, wrapped by the list.
///
/// Expected behavior:
/// - the stage reports both paths: the wrapper runs it over the whole
///   workspace, and what it judges against the base is the change as it was
///   measured, not an unknown one.
#[test]
fn a_wrapped_stage_still_reads_the_change_against_the_base_when_the_list_changes() {
    let fake = Fake::clean();
    let changed = |path: &str| Changed {
        path: path.to_owned(),
        deleted: false,
    };
    let context = Context::load(&fake).map(|mut context| {
        context.change = Change::Known {
            base: "main".to_owned(),
            from: "0123456789ab".to_owned(),
            paths: vec![changed("a.rs"), changed("known.toml")],
        };
        context
    });

    let outcome = context.map_or_else(
        |_| Outcome::default(),
        |context| listed(Box::new(Reads), &ROSTER).run(&context, &fake),
    );

    let mut paths: Vec<&str> = outcome
        .findings
        .iter()
        .filter(|finding| finding.lint == "STRUCT-001")
        .map(|finding| finding.path.as_str())
        .collect();
    paths.sort_unstable();
    assert_eq!(paths, ["a.rs", "known.toml"]);
}
