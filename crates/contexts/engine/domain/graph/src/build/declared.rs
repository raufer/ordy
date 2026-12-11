// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a codebase's declarations of loads write that gives no edge, kept beside a graph's content and not frozen (2.74 and 2.75 of `docs/spec/graph.md`).

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use super::builder::Builder;

/// One load that a declaration writes and that gives no edge, a missing
/// name, or a directive of `ordy` with another verb: the path of its file,
/// the line of its `#`, and what it writes, the name or the verb.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeclaredLoad {
    /// The path of the file that writes it.
    pub path: String,
    /// The line on which the declaration's `#` stands.
    pub line: Option<NonZeroU32>,
    /// The name as the declaration lists it, or the verb as it is written.
    pub written: String,
}

/// What the declarations given write that gives no edge (2.74, 2.75 of
/// `docs/spec/graph.md`), each list in the order of the paths, then the
/// lines, then what is written, each item once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declarations {
    /// Each name that a declaration of loads lists and that names nothing
    /// that the codebase holds or that stands outside it: a missing name.
    pub missing: Vec<DeclaredLoad>,
    /// Each declaration of ordy's own written with another verb than
    /// `loads`, by that verb.
    pub other: Vec<DeclaredLoad>,
}

/// Which of the two lists of [`Declarations`] a thing that a declaration
/// writes stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Form {
    /// A name that names nothing.
    Missing,
    /// A declaration of another verb.
    Other,
}

/// What the declarations given write that gives no edge, each once.
pub(super) type Kept = BTreeSet<(Form, DeclaredLoad)>;

impl Builder {
    /// Gives a name that a declaration of loads of the file at `path`
    /// lists, on `line`, and that names nothing (2.74).
    pub fn declared_missing(&mut self, path: &str, line: Option<NonZeroU32>, name: &str) {
        self.keep(Form::Missing, path, line, name);
    }

    /// Gives a declaration of ordy's own in the file at `path`, on `line`,
    /// written with the verb `verb`, which is not `loads` (2.75).
    pub fn declared_other(&mut self, path: &str, line: Option<NonZeroU32>, verb: &str) {
        self.keep(Form::Other, path, line, verb);
    }

    /// Keeps one thing that a declaration writes, in the list of `form`.
    fn keep(&mut self, form: Form, path: &str, line: Option<NonZeroU32>, written: &str) {
        let declared = DeclaredLoad {
            path: path.to_owned(),
            line,
            written: written.to_owned(),
        };
        self.declared.insert((form, declared));
    }

    /// Returns what the declarations given write that gives no edge: the
    /// missing names, and the declarations of another verb.
    #[must_use]
    pub fn declarations(&self) -> Declarations {
        let mut declarations = Declarations::default();
        for (form, declared) in &self.declared {
            match form {
                Form::Missing => declarations.missing.push(declared.clone()),
                Form::Other => declarations.other.push(declared.clone()),
            }
        }
        declarations
    }
}
