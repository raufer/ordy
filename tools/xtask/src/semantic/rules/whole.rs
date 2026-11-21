// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads everything that the files under `.perch/rules/` state, and judges
//! what can be judged of it with no far side.
//!
//! The rule files and the file of their labelled cases are read together
//! ([`read`]): the form of each item, the ranges, a document that is not
//! there, a rule over a part's language whose document states none, a
//! `where` that covers no tracked file ([`standing`]), and a case whose
//! rule, file or unit is not there ([`held`]). Each is a finding of
//! [`LINT`](crate::semantic::LINT), and the command gives them whatever it
//! is asked: a change's run and a measurement read through here.
//!
//! So does the stage `rule-files` of `verify` ([`RuleFiles`]), so that a
//! rule file or a case with such a fault cannot land where nobody runs the
//! command. It runs when a change touches `.perch/`, and under `--all`. It
//! starts git once, for the tracked files, and no other program, and it
//! reaches nothing. It does not judge anything that a model answers:
//! whether a rule's sentence holds of a file, and whether a case answers
//! as it is labelled, are the command's, which a maintainer runs.

use std::path::Path;

use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::semantic::cases::{self, Case, Planted, held};
use crate::semantic::rules::{self, Rule, standing};
use crate::stage::{Decision, Kind, Stage};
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
pub struct RuleFiles;

impl Stage for RuleFiles {
    fn name(&self) -> &'static str {
        "rule-files"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        if context.change.touches(".perch/") {
            Decision::Run
        } else {
            Decision::Skip(context.change.untouched("nothing under `.perch/`"))
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let whole = read(system, &context.root);
        Outcome {
            findings: whole.faults,
            failures: whole.failures,
        }
    }
}
