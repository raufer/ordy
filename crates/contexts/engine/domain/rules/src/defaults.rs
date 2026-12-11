// SPDX-License-Identifier: MIT OR Apache-2.0
//! The default rules: the two rules that the program declares itself, no file holding them, each with why it holds and what to do with a breach (section 11 of `docs/spec/rules.md`).

use graph::{Followed, IMPORT_STATEMENT, Kind, Point, Selector};

use crate::rule::{Forbids, Form, Grain, Rule, Subject, Universe};

/// The id of the default rule that no two source files load each other at
/// import through import statements (11.2).
pub const NO_CYCLE_AT_IMPORT: &str = "ordy/no-cycle-at-import";

/// The id of the default rule that no source file writes a missing name
/// (11.3).
pub const NO_MISSING_IMPORT: &str = "ordy/no-missing-import";

/// What to do with a possible breach of [`NO_MISSING_IMPORT`] whose missing
/// part's file would stand at a path that the repository's own ignore rules
/// ignore, as a file that a build writes (11.4).
pub const AT_AN_IGNORED_PATH: &str = "Commit the file that the name names, which the repository's ignore rules leave out of its history, or import a module that exists.";

/// A rule that the program declares itself, with why it holds and what to
/// do with a breach, as its author, the program, says them (11.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultRule {
    /// The rule.
    pub rule: Rule,
    /// Why it holds.
    pub why: &'static str,
    /// What to do with a breach.
    pub fix: &'static str,
}

/// Returns the default rules, `ordy/no-cycle-at-import` and then
/// `ordy/no-missing-import` (11.1 to 11.4): the one acyclic over the source
/// files at the grain of files, following the edges at import of import
/// statements alone; the other a forbid with `direct = true` from the
/// source files into every missing name, up to the point `mentioned`; each
/// in the universe of the sources.
#[must_use]
pub fn defaults() -> [DefaultRule; 2] {
    let sources = || Subject {
        set: Selector::of_kind(Kind::Source),
        grain: Grain::Files,
    };
    [
        DefaultRule {
            rule: Rule {
                id: NO_CYCLE_AT_IMPORT.to_owned(),
                form: Form::Acyclic { subject: sources() },
                followed: Followed::naming(Point::AtImport, &[IMPORT_STATEMENT]),
                universe: Universe::Sources,
            },
            why: "A cycle at import makes the order in which modules are first imported decide whether the program starts.",
            fix: "Move what both files need into a module that imports neither, or import it where it is used.",
        },
        DefaultRule {
            rule: Rule {
                id: NO_MISSING_IMPORT.to_owned(),
                form: Form::Forbid {
                    subject: sources(),
                    to: Selector::every_missing(),
                    forbids: Forbids::Naming,
                    avoiding: None,
                },
                followed: Followed::up_to(Point::Mentioned),
                universe: Universe::Sources,
            },
            why: "An import of a name that does not exist fails when the statement runs.",
            fix: "Import a module that exists, or add the file that the name names.",
        },
    ]
}

#[cfg(test)]
mod tests;
