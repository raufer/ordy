// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that import, list or run modules by their names: which call
//! one is, by what is called as written, and which of its arguments names
//! the modules; and that argument's value, folded as a computed string is,
//! of which every value is kept.
//!
//! A call is one of them where what is called is the callee's name alone,
//! or written after the last name of the module that holds it:
//! `import_module` or `importlib.import_module`, `__import__` or
//! `importlib.__import__`, `find_spec` or `util.find_spec`, `patch`,
//! `mock.patch` or pytest's `mocker.patch`. A
//! method of the same name on anything else, `client.patch(url)` or a
//! finder's `find_spec`, is another function.

use facts::{Callee, Values};
use fold::Shape;
use ruff_python_ast::{Expr, ExprCall, Number};

use super::anchor::{Folding, Start};

/// The argument of a call that names its modules, as the call is given it.
#[derive(Clone, Copy)]
pub(crate) enum Given<'a> {
    /// An expression whose value is the name, or the names' prefix.
    Name(&'a Expr),
    /// The name of `__import__`, read at its level, and whether the call is
    /// given a list of names that may be other than empty, which it imports
    /// beneath its module too.
    Imported {
        /// The expression whose value is the name.
        name: &'a Expr,
        /// Whether a list of names is given.
        listed: bool,
        /// Where the name is read from.
        level: Level,
    },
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
            Self::Name(expression)
            | Self::Imported {
                name: expression, ..
            }
            | Self::Path(expression) => Some(expression),
            Self::Absent => None,
        }
    }
}

/// Where `__import__` reads its name from, as its `level` argument says.
#[derive(Clone, Copy)]
pub(crate) enum Level {
    /// From the top: no level given, or the literal 0.
    Top,
    /// From the file's package, as a relative name with this many dots is,
    /// a literal level of 1 or more.
    Up(u8),
    /// A level that is no literal integer, which the text does not work out.
    Unknown,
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
        ("__import__", None | Some("builtins" | "importlib")) => Callee::Import,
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
            let level = at(4, "level").map_or(Level::Top, level);
            at(0, "name").map_or(Given::Absent, |name| Given::Imported {
                name,
                listed,
                level,
            })
        }
        Callee::ImportModule | Callee::FindSpec | Callee::ResolveName => named(0, "name"),
        Callee::ImportOrSkip => named(0, "modname"),
        Callee::Patch => named(0, "target"),
        Callee::Program | Callee::Pytest => Given::Absent,
    }
}

/// Returns the level that `expression` gives `__import__`: a literal
/// integer, 0 from the top and else the dots of a relative name; any other
/// expression, and a level above 255, which this reading does not keep, is not
/// worked out.
fn level(expression: &Expr) -> Level {
    let Expr::NumberLiteral(literal) = expression else {
        return Level::Unknown;
    };
    let Number::Int(level) = &literal.value else {
        return Level::Unknown;
    };
    match level.as_u8() {
        Some(0) => Level::Top,
        Some(dots) => Level::Up(dots),
        None => Level::Unknown,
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
/// string where it is none. The name of `__import__` given a level of 1 or
/// more is kept after that many dots, as the relative name that a `from`
/// statement writes for it, and any string where it follows an anchor;
/// any string where its level is not worked out, or where, after no
/// anchor, a name of its starts with a dot, or is empty at level 0, which
/// it does not import as written; after an anchor, the name is the
/// anchor's followed by what is written, as a folded string's is.
/// Where it is given a list of names, they are imported beneath its module
/// too: one known name is read as its prefix, followed by the dot that
/// joins a name to it, none after dots alone, and any other value as any
/// string after its prefix.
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
    let Given::Imported { listed, level, .. } = given else {
        return (folding.start, values);
    };
    let (start, values) = match level {
        Level::Top if folding.start.is_some() || !dot_first(&values) && !empty_name(&values) => {
            (folding.start, values)
        }
        Level::Up(dots) if folding.start.is_none() && !dot_first(&values) => {
            (None, below(dots, values))
        }
        Level::Top | Level::Up(_) | Level::Unknown => return (None, any()),
    };
    if !listed {
        return (start, values);
    }
    let values = match values {
        Values::Known(strings) => match strings.as_slice() {
            [one] => {
                let dot = if one.ends_with('.') { "" } else { "." };
                Values::Open {
                    prefix: format!("{one}{dot}"),
                    suffix: String::new(),
                }
            }
            _ => any(),
        },
        Values::Open { prefix, .. } => Values::Open {
            prefix,
            suffix: String::new(),
        },
    };
    (start, values)
}

/// Returns whether a name that `values` may be starts with a dot, which
/// `__import__` does not import as it is written: a known name, or the start
/// of an open value.
fn dot_first(values: &Values) -> bool {
    match values {
        Values::Known(strings) => strings.iter().any(|string| string.starts_with('.')),
        Values::Open { prefix, .. } => prefix.starts_with('.'),
    }
}

/// Returns whether `values` knows the empty name, which `__import__` imports
/// only at a level of 1 or more, as the package itself.
fn empty_name(values: &Values) -> bool {
    matches!(values, Values::Known(strings) if strings.iter().any(String::is_empty))
}

/// Returns `values`, the names of `__import__` at a level of `dots`, each
/// after that many dots, as a relative name is written.
fn below(dots: u8, values: Values) -> Values {
    let dots = ".".repeat(usize::from(dots));
    match values {
        Values::Known(strings) => Values::Known(
            strings
                .into_iter()
                .map(|string| format!("{dots}{string}"))
                .collect(),
        ),
        Values::Open { prefix, suffix } => Values::Open {
            prefix: format!("{dots}{prefix}"),
            suffix,
        },
    }
}
