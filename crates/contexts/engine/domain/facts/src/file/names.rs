// SPDX-License-Identifier: MIT OR Apache-2.0
//! A statement at a module's top level that sets, extends, removes from or
//! deletes a list of names, `__all__` or `__lazy_modules__`, as written.

use serde::{Deserialize, Serialize};

use super::place::Place;
use super::within::Guard;

/// Holds one statement that sets, extends, removes from or deletes a
/// module's list of names, with the names that it writes as string literals.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Names {
    /// Where the statement starts.
    pub place: Place,
    /// The guards that the statement stands in, from the outside in. It
    /// stands in no body: a name set inside one is no name of the module.
    pub guards: Vec<Guard>,
    /// Whether the statement sets the list, extends it, removes from it or
    /// deletes it.
    pub change: Change,
    /// The names that the statement writes as string literals, in the order
    /// written.
    pub names: Vec<String>,
    /// Whether those literals are every name that the statement gives.
    pub extent: Extent,
}

/// Names how a statement changes a list of names. Every statement at the
/// top level that changes the list is one of these, and none is left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    /// `= [...]`, or an annotated assignment with a value: the list is what
    /// the statement gives. `.clear()` is written as setting it to no name;
    /// and a statement that changes the list in a way that the text does
    /// not spell, as setting it to no literal, [`Extent::Partial`]: an
    /// augmented operator other than `+=`, `|=` and `-=`, the name among
    /// the targets of an unpacking, and an item or a slice of the list
    /// assigned or deleted.
    Sets,
    /// `+= [...]`, `|= {...}`, `.extend([...])`, `.update({...})`,
    /// `.append("…")`, `.add("…")` or `.insert(…, "…")`: what the statement
    /// gives joins the list.
    Extends,
    /// `.remove("…")`, `.discard("…")`, `.difference_update({...})`,
    /// `.pop(…)` or `-= {...}`: what the statement gives leaves the list; a
    /// `pop` gives no literal, and is [`Extent::Partial`].
    Removes,
    /// `del __all__`: the list is gone, and the statement gives no name.
    Deletes,
}

/// Names whether a statement's string literals are every name that it gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Extent {
    /// Every name that the statement gives is a string literal.
    Whole,
    /// A part of what it gives is no string literal, such as another
    /// module's list or a name: the literals are here, and the rest is not.
    /// The literals are those of a list, a tuple or a set written out, of
    /// two such joined by `+`, and of a method's one argument.
    Partial,
}
