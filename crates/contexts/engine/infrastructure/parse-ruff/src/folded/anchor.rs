// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folded value that may start with an anchor: a name that the file's
//! place gives, which reading the file alone does not know.
//!
//! `__name__` is the module's name, `__package__` and `__spec__.parent` its
//! package, and `X.__name__` the name of the module that the one import
//! binding `X` binds. Such a value is the anchor followed by a value of the
//! rest, which `ordy-fold`'s operations make. An anchor stands only at the
//! start: where a value with one is joined with a value of another start,
//! or is followed after something, or is read by any other operation, the
//! anchor is forgotten, read as any string followed by the rest, which
//! `ordy-fold`'s concatenation keeps true.

use std::rc::Rc;

use fold::{Shape, Value};

use super::fuel::{Fuel, WIDTH};

/// A name that the file's place gives a string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Start {
    /// `__name__`.
    Module,
    /// `__package__` or `__spec__.parent`.
    Package,
    /// `X.__name__`, where `X` is bound by the one import whose name in its
    /// statement starts at this offset.
    Imported(u32),
}

/// What an expression may be: a start, if any, and the value of the rest;
/// with whether it is a string, which a `+` reads. A copy shares the value
/// of the rest, so that a name's value, folded once, is held once however
/// many names and expressions read it.
#[derive(Clone)]
pub(super) struct Folding {
    /// The anchor that the value starts with, if any.
    pub(super) start: Option<Start>,
    /// The value of what follows the anchor, or of the whole.
    pub(super) rest: Rc<Value>,
    /// Whether every value that the expression gives is a `str`: where
    /// neither side of a `+` is one, the `+` may be arithmetic.
    pub(super) text: bool,
}

impl Folding {
    /// Returns any value, of which nothing is known, not even that it is a
    /// string.
    pub(super) fn anything() -> Self {
        Self::value(Value::anything())
    }

    /// Returns any string: a value of which nothing is known but that it is
    /// a `str`.
    pub(super) fn any_string() -> Self {
        Self::string(Value::anything())
    }

    /// Returns `rest`, a value of a `str`, with no anchor.
    pub(super) fn string(rest: impl Into<Rc<Value>>) -> Self {
        Self {
            start: None,
            rest: rest.into(),
            text: true,
        }
    }

    /// Returns `rest`, the text that `str` gives a value that may be no
    /// `str`, with no anchor.
    pub(super) fn value(rest: Value) -> Self {
        Self {
            start: None,
            rest: Rc::new(rest),
            text: false,
        }
    }

    /// Returns the value of the anchor `start` alone, a `str`.
    pub(super) fn anchored(start: Start) -> Self {
        Self {
            start: Some(start),
            rest: Rc::new(Value::literal("", WIDTH)),
            text: true,
        }
    }

    /// Returns the value with its anchor forgotten: any string, followed by
    /// the rest.
    pub(super) fn plain(self, fuel: &mut Fuel) -> Rc<Value> {
        match self.start {
            Some(_) => Rc::new(fuel.concat(&Value::anything(), &self.rest)),
            None => self.rest,
        }
    }

    /// Returns the one string that the value is, where it has no anchor and
    /// is a string known whole.
    pub(super) fn known(&self) -> Option<&str> {
        match (self.start, self.rest.shape()) {
            (None, Shape::Exact(text)) if self.text => Some(text),
            (None | Some(_), _) => None,
        }
    }

    /// Returns the value followed by `next`, a string. `next`'s anchor is
    /// kept where nothing comes before it, and forgotten otherwise.
    pub(super) fn then(self, next: Self, fuel: &mut Fuel) -> Self {
        let empty = self.start.is_none() && self.rest.shape() == Shape::Exact("");
        if empty && next.start.is_some() {
            return Self { text: true, ..next };
        }
        let after = next.plain(fuel);
        Self {
            start: self.start,
            rest: Rc::new(fuel.concat(&self.rest, &after)),
            text: true,
        }
    }

    /// Returns the value of an expression that is this or `other`: one
    /// anchor where both start with it, and none otherwise.
    pub(super) fn or(self, other: Self, fuel: &mut Fuel) -> Self {
        let text = self.text && other.text;
        if self.start == other.start {
            let rest = fuel.join(&self.rest, &other.rest);
            return Self {
                start: self.start,
                rest: Rc::new(rest),
                text,
            };
        }
        let one = self.plain(fuel);
        let two = other.plain(fuel);
        Self {
            text,
            ..Self::value(fuel.join(&one, &two))
        }
    }
}
