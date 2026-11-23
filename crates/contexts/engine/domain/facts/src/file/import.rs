// SPDX-License-Identifier: MIT OR Apache-2.0
//! One import, as its statement writes it, and the name that it binds.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use super::place::Place;
use super::within::{Body, Guard, Within};

/// Holds one import: one name that an import statement imports, as written.
/// A statement that imports several names, as `import a, b` does, is one
/// import for each, in the order written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Import {
    /// What the import names.
    pub imported: Imported,
    /// Where its statement starts, at `import`, `from` or `lazy`: the
    /// imports of one statement share it.
    pub place: Place,
    /// The bodies and the guards that its statement stands in, from the
    /// outside in; none at the top level of its module.
    pub within: Vec<Within>,
    /// Whether its statement is written with the soft keyword `lazy`, as
    /// `lazy import json` and `lazy from json import loads` are.
    pub lazy: bool,
    /// The first place after its statement where the name that it binds is
    /// used by code that runs while its module loads, as Python 3.15 runs
    /// it: a statement at the top level or in a class body, a class's
    /// bases, a decorator, a default value of a `def` or a `lambda`, a
    /// list, a set or a dict comprehension, an f-string or a t-string, and
    /// the first iterable of a generator expression. An augmented
    /// assignment to the name reads it, and is a use. No use is an
    /// annotation, with or without `from __future__ import annotations`,
    /// the value of a `type` alias, a type parameter's bound, the body of a
    /// `lambda` or of a generator expression, a `del`, a binding of the
    /// name again, a string in `__all__`, or `globals()[…]`; nor a name
    /// that a comprehension binds for itself, inside that comprehension. A
    /// use written before the statement counts for it in no case, inside a
    /// loop that runs the statement again too; a name that two imports
    /// bind gives each the first use after its own statement. What a name
    /// refers to at a place is not followed: a use written after another
    /// statement binds the name again still counts, and a class body's own
    /// names are not told from its module's. None where the
    /// file writes no such use; for a star import, which binds no name
    /// that its file writes; and for an import whose statement stands in
    /// the body of a function or a method, which does not run while its
    /// module loads.
    pub used_while_loading: Option<Place>,
}

/// Names what an import imports, in its statement's form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Imported {
    /// `import a.b.c`, or `import a.b.c as d`: a module, named from the top.
    Module {
        /// The module's dotted name as written, `a.b.c`.
        module: String,
        /// The name that `as` binds it to, if the statement gives one.
        alias: Option<String>,
    },
    /// `from a import b`, or `from .a import b as c`: one name of a module.
    Name {
        /// The module that `from` names.
        origin: Origin,
        /// The name imported from it, `b`.
        name: String,
        /// The name that `as` binds it to, if the statement gives one.
        alias: Option<String>,
    },
    /// `from a import *`: every public name of a module.
    Star {
        /// The module that `from` names.
        origin: Origin,
    },
}

/// Names the module that a `from` statement imports from, as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    /// `from a.b import …`: a module named from the top.
    Absolute {
        /// The module's dotted name as written, `a.b`.
        module: String,
    },
    /// `from .a import …` or `from .. import …`: a module named from the
    /// package of the file, by its dots.
    Relative {
        /// How many dots stand before the module: 1 for `.`, 2 for `..`.
        level: NonZeroU32,
        /// The dotted name written after the dots, if any: `a` for `.a`.
        module: Option<String>,
    },
}

impl Import {
    /// Returns the name that the import binds in its module: its alias,
    /// else the first part of its module for `import a.b.c`, else the name
    /// that it imports; none for a star import.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::num::NonZeroU32;
    ///
    /// use importa_facts::{Import, Imported, Place};
    ///
    /// let import = Import {
    ///     imported: Imported::Module { module: "os.path".to_owned(), alias: None },
    ///     place: Place { line: NonZeroU32::MIN, column: NonZeroU32::MIN },
    ///     within: Vec::new(),
    ///     lazy: false,
    ///     used_while_loading: None,
    /// };
    ///
    /// assert_eq!(import.binds(), Some("os"));
    /// ```
    #[must_use]
    pub fn binds(&self) -> Option<&str> {
        match &self.imported {
            Imported::Module {
                alias: Some(alias), ..
            }
            | Imported::Name {
                alias: Some(alias), ..
            } => Some(alias),
            Imported::Module {
                module,
                alias: None,
            } => module.split('.').next(),
            Imported::Name {
                name, alias: None, ..
            } => Some(name),
            Imported::Star { .. } => None,
        }
    }

    /// Returns the bodies that the import's statement stands in, from the
    /// outside in.
    pub fn bodies(&self) -> impl Iterator<Item = &Body> {
        self.within.iter().filter_map(|within| match within {
            Within::Body(body) => Some(body),
            Within::Guard(_) => None,
        })
    }

    /// Returns the guards that the import's statement stands in, from the
    /// outside in.
    pub fn guards(&self) -> impl Iterator<Item = Guard> {
        self.within.iter().filter_map(|within| match within {
            Within::Guard(guard) => Some(*guard),
            Within::Body(_) => None,
        })
    }
}
