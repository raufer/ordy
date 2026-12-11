// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that import, list or run modules by their names: which call
//! one is, by what is called as written, and which of its arguments names
//! the modules; and that argument's value, folded as a computed string is,
//! of which every value is kept.
//!
//! A call is one of them where what is called is the callee's name alone,
//! or written after the last name of the module that holds it:
//! `import_module` or `importlib.import_module`, `find_spec` or
//! `util.find_spec`, `patch`, `mock.patch` or pytest's `mocker.patch`. A
//! method of the same name on anything else, `client.patch(url)` or a
//! finder's `find_spec`, is another function.

use facts::{Callee, Values};
use fold::Shape;
use ruff_python_ast::{Expr, ExprCall};

use super::anchor::{Folding, Start};

/// The argument of a call that names its modules, as the call is given it.
#[derive(Clone, Copy)]
pub(crate) enum Given<'a> {
    /// An expression whose value is the name, or the names' prefix.
    Name(&'a Expr),
    /// The name of `__import__` given a list of names that may be other
    /// than empty, which it imports beneath its module too.
    Listed(&'a Expr),
    /// The path of a call that lists modules, read as the prefix of the
    /// names that it gives where it is a package's `__path__`.
    Path(&'a Expr),
    /// Not given: any string.
    Absent,
}

impl<'a> Given<'a> {
    /// Returns the expression given, where one is.
    pub(crate) const fn expression(self) -> Option<&'a Expr> {
        match self {
            Self::Name(expression) | Self::Listed(expression) | Self::Path(expression) => {
                Some(expression)
            }
            Self::Absent => None,
        }
    }
}

/// Returns which call `call` is and what is called, as written; none where
/// it is none of [`Callee`]'s, such as a method of the same name on what is
/// no chain of names, `load().patch(...)`.
pub(crate) fn callee(call: &ExprCall) -> Option<(Callee, Option<String>)> {
    let mut names = Vec::new();
    let mut at = &*call.func;
    while let Expr::Attribute(attribute) = at {
        names.push(attribute.attr.id.as_str());
        at = &attribute.value;
    }
    let Expr::Name(name) = at else {
        return None;
    };
    names.push(name.id.as_str());
    let (last, before) = match names.as_slice() {
        [last] => (*last, None),
        [last, before, ..] => (*last, Some(*before)),
        [] => return None,
    };
    let callee = match (last, before) {
        ("walk_packages", None | Some("pkgutil")) => Callee::WalkPackages,
        ("iter_modules", None | Some("pkgutil")) => Callee::IterModules,
        ("resolve_name", None | Some("pkgutil")) => Callee::ResolveName,
        ("import_module", None | Some("importlib")) => Callee::ImportModule,
        ("__import__", None | Some("builtins")) => Callee::Import,
        ("importorskip", None | Some("pytest")) => Callee::ImportOrSkip,
        ("find_spec", None | Some("util")) => Callee::FindSpec,
        ("patch", None | Some("mock" | "mocker")) => Callee::Patch,
        _ => return None,
    };
    names.reverse();
    Some((callee, Some(names.join("."))))
}

/// Returns the argument of `call`, a call of `callee`, that names its
/// modules, by its place among the positional arguments or by its keyword.
pub(crate) fn given(call: &ExprCall, callee: Callee) -> Given<'_> {
    let arguments = &call.arguments;
    let at = |place: usize, keyword: &str| {
        arguments.args.get(place).or_else(|| {
            arguments
                .keywords
                .iter()
                .find(|each| {
                    each.arg
                        .as_ref()
                        .is_some_and(|arg| arg.id.as_str() == keyword)
                })
                .map(|each| &each.value)
        })
    };
    let named = |place: usize, keyword: &str| at(place, keyword).map_or(Given::Absent, Given::Name);
    match callee {
        Callee::WalkPackages | Callee::IterModules => {
            let prefix = at(1, "prefix").filter(|prefix| !empty(prefix));
            match (prefix, at(0, "path")) {
                (Some(prefix), _) => Given::Name(prefix),
                (None, Some(path)) => Given::Path(path),
                (None, None) => Given::Absent,
            }
        }
        Callee::Import => {
            let listed = at(3, "fromlist").is_some_and(|names| !empty(names));
            match at(0, "name") {
                Some(name) if listed => Given::Listed(name),
                Some(name) => Given::Name(name),
                None => Given::Absent,
            }
        }
        Callee::ImportModule | Callee::FindSpec | Callee::ResolveName => named(0, "name"),
        Callee::ImportOrSkip => named(0, "modname"),
        Callee::Patch => named(0, "target"),
        Callee::Program | Callee::Pytest => Given::Absent,
    }
}

/// Returns whether `expression` is written as nothing: `None`, an empty
/// text, or an empty list or tuple.
fn empty(expression: &Expr) -> bool {
    if let Expr::StringLiteral(text) = expression {
        return text.value.to_str().is_empty();
    }
    if let Expr::List(items) = expression {
        return items.elts.is_empty();
    }
    if let Expr::Tuple(items) = expression {
        return items.elts.is_empty();
    }
    matches!(expression, Expr::NoneLiteral(_))
}

/// Returns the value that the facts keep of `folding`, a call's argument,
/// whatever it is: its anchor, and its known strings in order and each
/// once, or its open value; any string where it is not worked out; no
/// string where it is none. Where `given` is [`Given::Listed`], the names
/// of a list beneath the module are imported too: one known name is read
/// as its prefix, followed by a dot, and any other value as any string
/// after its prefix.
pub(super) fn value(folding: &Folding, given: Given<'_>) -> (Option<Start>, Values) {
    let any = || Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };
    let values = match folding.rest.shape() {
        Shape::Exact(text) => Values::Known(vec![text.to_owned()]),
        Shape::Several(strings) => Values::Known(strings.iter().cloned().collect()),
        Shape::Open { prefix, suffix } => Values::Open {
            prefix: prefix.to_owned(),
            suffix: suffix.to_owned(),
        },
        Shape::Anything => any(),
        Shape::Nothing => Values::Known(Vec::new()),
    };
    if !matches!(given, Given::Listed(_)) {
        return (folding.start, values);
    }
    let values = match values {
        Values::Known(strings) => match strings.as_slice() {
            [one] => Values::Open {
                prefix: format!("{one}."),
                suffix: String::new(),
            },
            _ => any(),
        },
        Values::Open { prefix, .. } => Values::Open {
            prefix,
            suffix: String::new(),
        },
    };
    (folding.start, values)
}
