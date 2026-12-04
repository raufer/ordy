// SPDX-License-Identifier: MIT OR Apache-2.0
//! A computed string's values, kept where they may name a module or a
//! package.

use serde::{Deserialize, Serialize};

use super::place::Place;

/// Holds what a computed string may be, an f-string, a `+`, a `%`, a
/// `.format` or a `.join` that the file writes, where that may name a module
/// or a package under which one stands: a name that the file's place gives
/// it to start with, if any, then the strings that may follow.
///
/// A folded string is kept only where it may name a module or a package:
/// known strings, those of them that read as dotted names; an open value
/// whose prefix holds a dot and reads as the start of a dotted name; and,
/// after an anchor, known strings or a prefix that are empty or start with a
/// dot that a dotted name follows. Of the strings that the expression can
/// be, every one that may name a module or a package so is one that the
/// folded string admits, as the file's own text sets the names it reads; it
/// may admit more. Not admitted so: a name that a metaclass's `__prepare__`
/// gives a class's body, which no text of the file sets; and a write that
/// reaches the module, `sys` or `builtins` otherwise than the forms that the
/// extractor reads, such as `import_module(__name__).X = …`,
/// `getattr(builtins, "exec")` or a name bound to `sys` by an assignment.
///
/// The facts hold one folded string for each anchor and value in each
/// innermost enclosure, where the first of them is written: how many times
/// a file writes it there is not kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folded {
    /// A name that the file's place gives, which the value starts with,
    /// where it starts with one.
    pub start: Option<Anchor>,
    /// What follows the anchor, or the whole string where there is none.
    pub value: Values,
    /// Where the first computed string of this value in its enclosure
    /// starts.
    pub place: Place,
    /// The innermost body or guard that it stands in, by its index among the
    /// facts' enclosures; none at the top level of its module.
    pub within: Option<u32>,
}

/// Names what a computed string may be: these strings, or any string that
/// starts and ends so.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Values {
    /// These strings and no other, in order, each once; no string, where
    /// the list is empty.
    Known(Vec<String>),
    /// Every string that starts with the prefix and ends with the suffix,
    /// the two of which may share characters of a string; any string, where
    /// both are empty.
    Open {
        /// What every string starts with.
        prefix: String,
        /// What every string ends with.
        suffix: String,
    },
}

/// Names a name that the file's place gives a string, which reading the
/// file alone does not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Anchor {
    /// `__name__`: the module's own name, or `__main__` where the file runs
    /// as a script.
    Module,
    /// `__package__` or `__spec__.parent`: the module's package, which is
    /// the module's own name for a package's `__init__.py`, and else the
    /// package that the module stands in: the empty text for a module at the
    /// top, and `None` where the file runs as a script.
    Package,
    /// `X.__name__`, where every binding of `X` where it is read is the
    /// import that the facts hold at this index: the name of the module
    /// that the import binds, where it binds a module. That is the name the
    /// import writes, which linking resolves, and not always the module's
    /// own `__name__`: a module aliased in `sys.modules` reports its own,
    /// as `os.path` reports `posixpath`, and that is left to linking.
    Imported(u32),
}
