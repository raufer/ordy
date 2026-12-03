// SPDX-License-Identifier: MIT OR Apache-2.0
//! One import, as its statement writes it, and the name that it binds.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use super::place::Place;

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
    /// The innermost body or guard that its statement stands in, by its
    /// index among the facts' enclosures; none at the top level of its
    /// module.
    pub within: Option<u32>,
    /// Whether its statement is written with the soft keyword `lazy`, as
    /// `lazy import json` and `lazy from json import loads` are.
    pub lazy: bool,
    /// The first place where the name that it binds is used by code that
    /// runs while its module loads, as Python 3.15 runs it, read wide where
    /// the text does not decide. What runs is a statement at the top level
    /// or in a class body, a class's bases, a decorator, a default value of
    /// a `def` or a `lambda`, a comprehension, an f-string or a t-string;
    /// and a generator expression counts whole, since the text does not say
    /// whether it is consumed where it stands. An augmented assignment to
    /// the name reads it, and is a use. No use is an annotation, with or
    /// without `from __future__ import annotations`, the value of a `type`
    /// alias, a type parameter's bound, the body of a `lambda` or of a
    /// function, the body of an `if TYPE_CHECKING:`, a `del`, a binding of
    /// the name again, a string in `__all__`, or `globals()[…]`; nor a name
    /// that a comprehension or a generator expression binds for itself,
    /// inside it. The place is the first such use written after the
    /// statement; for a statement in the body of a `for` or a `while` that
    /// stands in no function, it is the first written anywhere in the body
    /// of the outermost such loop, before the statement too, since the loop
    /// runs it again. A name that two imports bind gives each its own. What
    /// a name refers to at a place is not followed: a use written after
    /// another statement binds the name again still counts, and a class
    /// body's own names are not told from its module's. None where the file
    /// writes no such use; for a star import, which binds no name that its
    /// file writes; and for an import whose statement stands in the body of
    /// a function, a method or an `if TYPE_CHECKING:`, which does not run
    /// while its module loads.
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
    /// Returns the name that the import binds in its module, by the rule of
    /// [`Imported::binds`].
    ///
    /// # Examples
    ///
    /// ```
    /// use std::num::NonZeroU32;
    ///
    /// use ordy_facts::{Import, Imported, Place};
    ///
    /// let import = Import {
    ///     imported: Imported::Module { module: "os.path".to_owned(), alias: None },
    ///     place: Place { line: NonZeroU32::MIN, column: NonZeroU32::MIN },
    ///     within: None,
    ///     lazy: false,
    ///     used_while_loading: None,
    /// };
    ///
    /// assert_eq!(import.binds(), Some("os"));
    /// ```
    #[must_use]
    pub fn binds(&self) -> Option<&str> {
        self.imported.binds()
    }
}

impl Imported {
    /// Returns the name that an import of this form binds in its module,
    /// by the rule of [`ImportText::binds`].
    #[must_use]
    pub fn binds(&self) -> Option<&str> {
        self.text().binds()
    }

    /// Returns what the import's statement writes of it, as borrowed text.
    #[must_use]
    pub fn text(&self) -> ImportText<'_> {
        match self {
            Imported::Module { module, alias } => ImportText::Module {
                module,
                alias: alias.as_deref(),
            },
            Imported::Name { name, alias, .. } => ImportText::Name {
                name,
                alias: alias.as_deref(),
            },
            Imported::Star { .. } => ImportText::Star,
        }
    }
}

/// What an import statement writes of one name, as borrowed text: the form
/// that the rule of a bound name reads, so that a reader of the statement
/// asks the rule without making an [`Imported`]. It is no part of the facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportText<'text> {
    /// `import a.b.c`, with its alias, if it writes one.
    Module {
        /// The module, as written.
        module: &'text str,
        /// The name that `as` gives it.
        alias: Option<&'text str>,
    },
    /// A name of a `from` statement, with its alias, if it writes one.
    Name {
        /// The name, as written.
        name: &'text str,
        /// The name that `as` gives it.
        alias: Option<&'text str>,
    },
    /// The star of a `from` statement.
    Star,
}

impl<'text> ImportText<'text> {
    /// Returns the name that an import binds in its module: its alias,
    /// else the first part of its module for `import a.b.c`, else the name
    /// that it imports; none for a star import. The one rule of a bound
    /// name, which [`Imported::binds`] and [`Import::binds`] give.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_facts::ImportText;
    ///
    /// assert_eq!(ImportText::Module { module: "os.path", alias: None }.binds(), Some("os"));
    /// assert_eq!(ImportText::Name { name: "fixture", alias: Some("fx") }.binds(), Some("fx"));
    /// assert_eq!(ImportText::Star.binds(), None);
    /// ```
    #[must_use]
    pub fn binds(self) -> Option<&'text str> {
        match self {
            ImportText::Module {
                alias: Some(alias), ..
            }
            | ImportText::Name {
                alias: Some(alias), ..
            } => Some(alias),
            ImportText::Module {
                module,
                alias: None,
            } => module.split('.').next(),
            ImportText::Name { name, alias: None } => Some(name),
            ImportText::Star => None,
        }
    }
}
