// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the statements at a module's top level that change one of its two
//! lists of names, `__all__` and `__lazy_modules__`.
//!
//! A statement is read where it stands in no body, and is one of these: an
//! assignment to the name, plain or annotated, which sets the list; an
//! augmented one, which extends it with `+=` or `|=` and removes from it
//! with `-=`; a call, alone in its statement, of the name's `extend`,
//! `update`, `append`, `add` or `insert`, which extends it, of its
//! `remove`, `discard`, `difference_update` or `pop`, which removes from
//! it, or of its `clear`, which sets it to no name; and `del` of the name,
//! which deletes it. What changes the list otherwise is read as setting it
//! to names that the text does not give: another augmented operator, the
//! name among the targets of an unpacking, and an item or a slice of the
//! list assigned or deleted.

use facts::{Change, Extent, Guard, Names, Within};
use ruff_python_ast::{
    Expr, Operator, StmtAnnAssign, StmtAssign, StmtAugAssign, StmtDelete, StmtExpr,
};

use super::statements::Walk;

/// The names that a statement gives as string literals, and whether they
/// are every name that it gives.
type Given = (Vec<String>, Extent);

/// Returns no name, of a statement that gives names that the text does not
/// spell.
const fn unread() -> Given {
    (Vec::new(), Extent::Partial)
}

/// Returns the string literals among what `expression` gives, and whether
/// they are the whole of it: of a list, a tuple or a set written out, each
/// element that is a string literal; of two such joined by `+`, those of
/// both; and of anything else nothing, in part.
fn literals(expression: &Expr) -> Given {
    let mut names = Vec::new();
    let whole = gathered(expression, &mut names);
    let extent = if whole {
        Extent::Whole
    } else {
        Extent::Partial
    };
    (names, extent)
}

/// Adds to `names` the string literals that `expression` gives, and returns
/// whether they are the whole of it.
fn gathered(expression: &Expr, names: &mut Vec<String>) -> bool {
    let elements = if let Expr::List(list) = expression {
        &list.elts
    } else if let Expr::Tuple(tuple) = expression {
        &tuple.elts
    } else if let Expr::Set(set) = expression {
        &set.elts
    } else if let Expr::BinOp(joined) = expression
        && matches!(joined.op, Operator::Add)
    {
        let left = gathered(&joined.left, names);
        let right = gathered(&joined.right, names);
        return left && right;
    } else {
        return false;
    };
    let mut whole = true;
    for element in elements {
        if let Expr::StringLiteral(literal) = element {
            names.push(literal.value.to_str().to_owned());
        } else {
            whole = false;
        }
    }
    whole
}

/// Returns the one name that `argument` gives, where it is a string
/// literal.
fn one(argument: Option<&Expr>) -> Given {
    if let Some(Expr::StringLiteral(literal)) = argument {
        (vec![literal.value.to_str().to_owned()], Extent::Whole)
    } else {
        unread()
    }
}

/// Adds to `names` each name that `target` changes otherwise than by being
/// assigned whole: a name among the targets of an unpacking, and a name
/// whose item or slice is the target.
fn reached<'a>(target: &'a Expr, names: &mut Vec<&'a str>) {
    if let Expr::Tuple(tuple) = target {
        for element in &tuple.elts {
            inside(element, names);
        }
    } else if let Expr::List(list) = target {
        for element in &list.elts {
            inside(element, names);
        }
    } else if let Expr::Starred(starred) = target {
        inside(&starred.value, names);
    } else if let Expr::Subscript(item) = target
        && let Expr::Name(name) = &*item.value
    {
        names.push(name.id.as_str());
    }
}

/// Adds to `names` each name that an unpacking into `target` binds or
/// reaches.
fn inside<'a>(target: &'a Expr, names: &mut Vec<&'a str>) {
    if let Expr::Name(name) = target {
        names.push(name.id.as_str());
    } else {
        reached(target, names);
    }
}

impl Walk<'_> {
    /// Keeps a statement that starts at `offset` and changes the list named
    /// `name`, where that is one of the two lists and the statement stands
    /// in no body.
    fn lists(&mut self, name: &str, offset: usize, change: Change, given: Given) {
        if self.bodies > 0 {
            return;
        }
        let place = self.lines.place(offset);
        let guards: Vec<Guard> = self
            .within
            .iter()
            .filter_map(|within| match within {
                Within::Guard(guard) => Some(*guard),
                Within::Body(_) => None,
            })
            .collect();
        let list = match name {
            "__all__" => &mut self.found.all,
            "__lazy_modules__" => &mut self.found.lazy_modules,
            _ => return,
        };
        let (names, extent) = given;
        list.push(Names {
            place,
            guards,
            change,
            names,
            extent,
        });
    }

    /// Keeps each list that `target` changes otherwise than by being
    /// assigned whole, as set to names that the text does not give.
    fn reaches(&mut self, target: &Expr, offset: usize) {
        let mut names = Vec::new();
        reached(target, &mut names);
        for name in names {
            self.lists(name, offset, Change::Sets, unread());
        }
    }

    /// Reads `__all__ = [...]`, for each of its targets.
    pub(super) fn assigned(&mut self, assign: &StmtAssign) {
        let offset = assign.range.start().to_usize();
        for target in &assign.targets {
            if let Expr::Name(name) = target {
                let given = literals(&assign.value);
                self.lists(name.id.as_str(), offset, Change::Sets, given);
            } else {
                self.reaches(target, offset);
            }
        }
    }

    /// Reads `__all__: list[str] = [...]`; an annotation with no value
    /// changes no list.
    pub(super) fn annotated(&mut self, assign: &StmtAnnAssign) {
        let Some(value) = &assign.value else {
            return;
        };
        let offset = assign.range.start().to_usize();
        if let Expr::Name(name) = &*assign.target {
            self.lists(name.id.as_str(), offset, Change::Sets, literals(value));
        } else {
            self.reaches(&assign.target, offset);
        }
    }

    /// Reads `__all__ += [...]`, `|=` and `-=`, and any other augmented
    /// assignment as setting the list to names that the text does not give.
    pub(super) fn augments(&mut self, assign: &StmtAugAssign) {
        let offset = assign.range.start().to_usize();
        let Expr::Name(name) = &*assign.target else {
            self.reaches(&assign.target, offset);
            return;
        };
        let (change, given) = match assign.op {
            Operator::Add | Operator::BitOr => (Change::Extends, literals(&assign.value)),
            Operator::Sub => (Change::Removes, literals(&assign.value)),
            Operator::Mult
            | Operator::MatMult
            | Operator::Div
            | Operator::Mod
            | Operator::Pow
            | Operator::LShift
            | Operator::RShift
            | Operator::BitXor
            | Operator::BitAnd
            | Operator::FloorDiv => (Change::Sets, unread()),
        };
        self.lists(name.id.as_str(), offset, change, given);
    }

    /// Reads `del __all__`, and `del` of an item or a slice of the list.
    pub(super) fn deleted(&mut self, target: &Expr, delete: &StmtDelete) {
        let offset = delete.range.start().to_usize();
        if let Expr::Name(name) = target {
            let given = (Vec::new(), Extent::Whole);
            self.lists(name.id.as_str(), offset, Change::Deletes, given);
        } else if let Expr::Tuple(tuple) = target {
            for element in &tuple.elts {
                self.deleted(element, delete);
            }
        } else if let Expr::List(list) = target {
            for element in &list.elts {
                self.deleted(element, delete);
            }
        } else {
            self.reaches(target, offset);
        }
    }

    /// Reads a call that is alone in its statement, of a method of one of
    /// the two lists.
    pub(super) fn called(&mut self, statement: &StmtExpr) {
        let Expr::Call(call) = &*statement.value else {
            return;
        };
        let Expr::Attribute(method) = &*call.func else {
            return;
        };
        let Expr::Name(list) = &*method.value else {
            return;
        };
        let argument = |at: usize| {
            if call.arguments.keywords.is_empty() {
                call.arguments.args.get(at)
            } else {
                None
            }
        };
        let (change, given) = match method.attr.id.as_str() {
            "extend" | "update" => (Change::Extends, argument(0).map_or_else(unread, literals)),
            "append" | "add" => (Change::Extends, one(argument(0))),
            "insert" => (Change::Extends, one(argument(1))),
            "remove" | "discard" => (Change::Removes, one(argument(0))),
            "difference_update" => (Change::Removes, argument(0).map_or_else(unread, literals)),
            "pop" => (Change::Removes, unread()),
            "clear" => (Change::Sets, (Vec::new(), Extent::Whole)),
            _ => return,
        };
        let offset = statement.range.start().to_usize();
        self.lists(list.id.as_str(), offset, change, given);
    }
}
