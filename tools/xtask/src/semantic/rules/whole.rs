// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads everything that the files under `.perch/rules/` state, and judges
//! what can be judged of it with no far side.
//!
//! The rule files and the file of their labelled cases are read together
//! ([`read`]): the form of each item, the ranges, a document that is not
//! there, a rule over a part's language whose document states none, a
//! `where` that covers no tracked file ([`standing`]), a case whose rule,
//! file or unit is not there, and a rule that no case and no planted
//! offender measures ([`held`]). Each is a finding of
//! [`LINT`](crate::semantic::LINT), and the command gives them whatever it
//! is asked: a change's run and a measurement read through here.
//!
//! So does the stage `semantic-files` of `verify` ([`SemanticFiles`]), so
//! that a rule file or a case with such a fault cannot land where nobody
//! runs the command. It runs for every change, as a stage does by default,
//! and not when nothing changed: a change that touches nothing under
//! `.perch/` can still take away what a rule or a case names, a hub that
//! loses its `## Language`, a test renamed under a labelled case, a file
//! moved out of a `where`. It starts git alone, once, to list what git
//! holds, and it reaches nothing. It does not judge anything that a model
//! answers: whether a rule's sentence holds of a file, and whether a case
//! answers as it is labelled, are the command's, which a maintainer runs.

use std::path::Path;

use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::semantic::cases::{self, Case, Planted, held};
use crate::semantic::rules::{self, Rule, standing};
use crate::stage::{Kind, Stage};
use crate::system::System;

/// Holds what the files under `.perch/rules/` gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Whole {
    /// Every rule that reads, in the order of the files' names.
    pub rules: Vec<Rule>,
    /// Every labelled case that reads, in the file's order.
    pub cases: Vec<Case>,
    /// Those of them that can be asked.
    pub askable: Vec<Case>,
    /// Every planted text that reads.
    pub planted: Vec<Planted>,
    /// A finding for each fault that is judged with no far side.
    pub faults: Vec<Finding>,
    /// Every tool that failed while the tree was read.
    pub failures: Vec<ToolFailure>,
}

/// Reads the rules and the cases of the repository at `root`, and judges
/// each against the tree.
#[must_use]
pub fn read(system: &dyn System, root: &Path) -> Whole {
    let read = rules::read(system, root);
    let text = system.read(&root.join(cases::PATH)).unwrap_or_default();
    let listed = cases::parse(&text);
    let held = held::judge(system, root, &read, &listed);
    let mut whole = Whole {
        faults: (read.faults.iter())
            .chain(&listed.faults)
            .chain(&held.faults)
            .chain(&held::unmeasured(&read.rules, &listed))
            .cloned()
            .collect(),
        ..Whole::default()
    };
    if !read.rules.is_empty() {
        match standing::tracked(system, root) {
            Ok(tracked) => {
                let standing = standing::faults(system, root, &read.rules, &tracked);
                whole.faults.extend(standing);
            }
            Err(failure) => whole.failures.push(failure),
        }
    }
    whole.faults.sort();
    whole.faults.dedup();
    whole.rules = read.rules;
    whole.cases = listed.cases;
    whole.askable = held.askable;
    whole.planted = listed.planted;
    whole
}

/// The stage that holds the rule files and their cases to what is judged
/// of them with no far side.
#[derive(Clone, Copy, Debug)]
pub struct SemanticFiles;

impl Stage for SemanticFiles {
    fn name(&self) -> &'static str {
        "semantic-files"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let whole = read(system, &context.root);
        Outcome {
            findings: whole.faults,
            failures: whole.failures,
        }
    }
}
