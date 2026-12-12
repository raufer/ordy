// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forms that are folded, each to an operation of `ordy-fold`; any
//! other expression is any string.
//!
//! A string literal is its text, `True`, `False` and `None` the text that
//! `str` gives them, and so is an integer within 64 bits. `a + b` is a
//! concatenation where either side is a string, and else may be arithmetic.
//! An f-string fills its fields, each with its expression's value where it
//! has no conversion other than `!s`, no format and no `=`. `t % args` and
//! `t.format(…)`, with `t` one known string, fill the template as
//! `template.rs` reads it; `sep.join((…))` and `sep.join([…])`, with no
//! starred item, join the items; `str(x)`, where `str` is the builtin, is
//! the value of `x`; `a if c else b` the join of the two. A name is the
//! join of the values of its bindings where every binding in the scope
//! that it is looked up in is a plain assignment, each folded in its own
//! scope; and `__name__`, `__package__`, `__spec__.parent` and `X.__name__`
//! are anchors (`anchor.rs`). A name met again while its own value is
//! folded, a step more than [`DEEPEST`] below the expression read, and
//! every value once the fuel is out (`fuel.rs`) are any string.

use std::collections::HashMap;

use ruff_python_ast::{
    ConversionFlag, Expr, ExprAttribute, ExprBinOp, ExprCall, ExprFString, FStringPartRef,
    InterpolatedElement, InterpolatedStringElement, Number, Operator,
};

use super::anchor::{Folding, Start};
use super::fuel::Fuel;
use super::scopes::{Found, How, Name, Scopes};

/// The deepest step of folding, counted from the expression read: each
/// operand and each name followed is a step.
pub(super) const DEEPEST: usize = 64;

/// The folding of one file's expressions.
pub(super) struct Folder<'a, 's> {
    /// The file's scopes and bindings.
    pub(super) scopes: &'s Scopes<'a>,
    /// The characters that the folding may still make.
    pub(super) fuel: Fuel,
    /// The value of each name in each scope that binds it, once folded,
    /// shared with each expression that reads it and never copied.
    memo: HashMap<(usize, Name<'a>), Folding>,
    /// The names whose values are being folded.
    open: Vec<(usize, Name<'a>)>,
}

impl<'a, 's> Folder<'a, 's> {
    /// Returns the folding of a file of `bytes` bytes, whose scopes are
    /// `scopes`.
    pub(super) fn new(scopes: &'s Scopes<'a>, bytes: usize) -> Self {
        Self {
            scopes,
            fuel: Fuel::of(bytes),
            memo: HashMap::new(),
            open: Vec::new(),
        }
    }

    /// Returns what `expression`, read in the scope at `scope`, may be,
    /// `depth` steps below the expression read.
    pub(super) fn fold(&mut self, expression: &'a Expr, scope: usize, depth: usize) -> Folding {
        if depth > DEEPEST || self.fuel.out() {
            return Folding::anything();
        }
        let depth = depth + 1;
        match expression {
            Expr::StringLiteral(literal) => {
                Folding::string(self.fuel.literal(literal.value.to_str()))
            }
            Expr::FString(text) => self.fstring(text, scope, depth),
            Expr::BooleanLiteral(boolean) => {
                let text = if boolean.value { "True" } else { "False" };
                Folding::value(self.fuel.literal(text))
            }
            Expr::NoneLiteral(_) => Folding::value(self.fuel.literal("None")),
            Expr::NumberLiteral(number) => match &number.value {
                Number::Int(integer) => integer.as_i64().map_or_else(Folding::anything, |value| {
                    Folding::value(self.fuel.literal(&value.to_string()))
                }),
                Number::Float(_) | Number::Complex { .. } => Folding::anything(),
            },
            Expr::BinOp(operation) => self.operation(operation, scope, depth),
            Expr::Call(call) => self.call(call, scope, depth),
            Expr::If(either) => {
                let body = self.fold(&either.body, scope, depth);
                let orelse = self.fold(&either.orelse, scope, depth);
                body.or(orelse, &mut self.fuel)
            }
            Expr::Name(name) => self.name(name.id.as_str(), scope, depth),
            Expr::Attribute(attribute) => self.attribute(attribute, scope),
            Expr::BoolOp(_)
            | Expr::Named(_)
            | Expr::UnaryOp(_)
            | Expr::Lambda(_)
            | Expr::Dict(_)
            | Expr::Set(_)
            | Expr::ListComp(_)
            | Expr::SetComp(_)
            | Expr::DictComp(_)
            | Expr::Generator(_)
            | Expr::Await(_)
            | Expr::Yield(_)
            | Expr::YieldFrom(_)
            | Expr::Compare(_)
            | Expr::TString(_)
            | Expr::BytesLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::Subscript(_)
            | Expr::Starred(_)
            | Expr::List(_)
            | Expr::Tuple(_)
            | Expr::Slice(_)
            | Expr::IpyEscapeCommand(_) => Folding::anything(),
        }
    }

    /// Returns the value of an empty string, the start of a template.
    pub(super) fn empty(&mut self) -> Folding {
        Folding::string(self.fuel.literal(""))
    }

    /// Returns `made` followed by the text `text`.
    pub(super) fn text(&mut self, made: Folding, text: &str) -> Folding {
        let text = Folding::string(self.fuel.literal(text));
        made.then(text, &mut self.fuel)
    }

    /// Returns `made` followed by any string.
    pub(super) fn open(&mut self, made: Folding) -> Folding {
        made.then(Folding::anything(), &mut self.fuel)
    }

    /// Returns the value of an f-string: its parts in a row.
    fn fstring(&mut self, text: &'a ExprFString, scope: usize, depth: usize) -> Folding {
        let mut made = self.empty();
        for part in &text.value {
            match part {
                FStringPartRef::Literal(literal) => made = self.text(made, &literal.value),
                FStringPartRef::FString(formatted) => {
                    for element in &formatted.elements {
                        made = match element {
                            InterpolatedStringElement::Literal(literal) => {
                                self.text(made, &literal.value)
                            }
                            InterpolatedStringElement::Interpolation(field) => {
                                let value = self.field(field, scope, depth);
                                made.then(value, &mut self.fuel)
                            }
                        };
                    }
                }
            }
        }
        made
    }

    /// Returns the value of one field of an f-string: its expression's,
    /// where it is written with no conversion other than `!s`, no format
    /// and no `=`.
    fn field(&mut self, field: &'a InterpolatedElement, scope: usize, depth: usize) -> Folding {
        let plain = matches!(field.conversion, ConversionFlag::None | ConversionFlag::Str);
        if plain && field.format_spec.is_none() && field.debug_text.is_none() {
            self.fold(&field.expression, scope, depth)
        } else {
            Folding::anything()
        }
    }

    /// Returns the value of `a + b` and of `t % args`.
    fn operation(&mut self, operation: &'a ExprBinOp, scope: usize, depth: usize) -> Folding {
        match operation.op {
            Operator::Add => {
                let left = self.fold(&operation.left, scope, depth);
                let right = self.fold(&operation.right, scope, depth);
                if left.text || right.text {
                    left.then(right, &mut self.fuel)
                } else {
                    Folding::anything()
                }
            }
            Operator::Mod => {
                let left = self.fold(&operation.left, scope, depth);
                match left.known().map(str::to_owned) {
                    Some(template) => self.percent(&template, &operation.right, scope, depth),
                    None => Folding {
                        text: left.text,
                        ..Folding::anything()
                    },
                }
            }
            Operator::Sub
            | Operator::Mult
            | Operator::MatMult
            | Operator::Div
            | Operator::Pow
            | Operator::LShift
            | Operator::RShift
            | Operator::BitOr
            | Operator::BitXor
            | Operator::BitAnd
            | Operator::FloorDiv => Folding::anything(),
        }
    }

    /// Returns the value of a call: `t.format(…)`, `sep.join(…)` or `str(x)`.
    fn call(&mut self, call: &'a ExprCall, scope: usize, depth: usize) -> Folding {
        let arguments = &call.arguments;
        if let Expr::Attribute(method) = &*call.func {
            let receiver = method.attr.id.as_str();
            if receiver == "format" {
                let template = self.fold(&method.value, scope, depth);
                return match template.known().map(str::to_owned) {
                    Some(template) => self.format(&template, arguments, scope, depth),
                    None => Folding {
                        text: template.text,
                        ..Folding::anything()
                    },
                };
            }
            if receiver == "join" {
                let separator = self.fold(&method.value, scope, depth);
                if !separator.text {
                    return Folding::anything();
                }
                return self.joined(separator, arguments, scope, depth);
            }
        }
        if let Expr::Name(called) = &*call.func
            && called.id.as_str() == "str"
            && self.scopes.given(scope, "str")
            && arguments.keywords.is_empty()
        {
            return match &*arguments.args {
                [] => self.empty(),
                [argument] if !argument.is_starred_expr() => {
                    let value = self.fold(argument, scope, depth);
                    Folding {
                        text: true,
                        ..value
                    }
                }
                [_, ..] => Folding::any_string(),
            };
        }
        Folding::anything()
    }

    /// Returns the value of `sep.join(…)`, the separator's value being
    /// `separator`: the items in a row, each two apart by the separator,
    /// where the one argument is a tuple or a list written with no starred
    /// item; any string otherwise.
    fn joined(
        &mut self,
        separator: Folding,
        arguments: &'a ruff_python_ast::Arguments,
        scope: usize,
        depth: usize,
    ) -> Folding {
        let items = match (&*arguments.args, arguments.keywords.is_empty()) {
            ([Expr::Tuple(items)], true) => &items.elts,
            ([Expr::List(items)], true) => &items.elts,
            _ => return Folding::any_string(),
        };
        if items.iter().any(Expr::is_starred_expr) {
            return Folding::any_string();
        }
        let separator = Folding::string(separator.plain(&mut self.fuel));
        let mut made = self.empty();
        for (at, item) in items.iter().enumerate() {
            if at > 0 {
                made = made.then(separator.clone(), &mut self.fuel);
            }
            let value = self.fold(item, scope, depth);
            made = made.then(value, &mut self.fuel);
        }
        made
    }

    /// Returns the value of an attribute: an anchor where it is
    /// `__spec__.parent` or `X.__name__` of an imported `X`.
    fn attribute(&self, attribute: &'a ExprAttribute, scope: usize) -> Folding {
        let Expr::Name(owner) = &*attribute.value else {
            return Folding::anything();
        };
        let owner = owner.id.as_str();
        match attribute.attr.id.as_str() {
            "parent" if owner == "__spec__" && self.scopes.given(scope, owner) => {
                Folding::anchored(Start::Package)
            }
            "__name__" => self.imported(owner, scope),
            _ => Folding::anything(),
        }
    }

    /// Returns the anchor of the module that the one import binding `owner`
    /// in the scope at `scope` binds; any value where no one import binds
    /// it there.
    fn imported(&self, owner: &'a str, scope: usize) -> Folding {
        let Some(named) = self.scopes.named(scope, owner) else {
            return Folding::anything();
        };
        match self.scopes.lookup(scope, &named) {
            Found::In(binder) if !self.scopes.unseen(binder) => {
                match self.scopes.ways(binder, &named) {
                    [How::Import(at)] => Folding::anchored(Start::Imported(*at)),
                    _ => Folding::anything(),
                }
            }
            Found::In(_) | Found::Unbound | Found::Class(..) | Found::Unknown => {
                Folding::anything()
            }
        }
    }

    /// Returns the prefix of the names that a call listing the modules of
    /// `path`, read in the scope at `scope`, gives where it is given no
    /// prefix: where `path` is `X.__path__` of an imported `X`, or
    /// `__path__` alone, its module's, the anchor followed by a dot; any
    /// string otherwise.
    pub(super) fn path(&mut self, path: &'a Expr, scope: usize) -> Folding {
        let anchored = if let Expr::Name(name) = path
            && name.id.as_str() == "__path__"
        {
            Folding::anchored(Start::Module)
        } else if let Expr::Attribute(attribute) = path
            && attribute.attr.id.as_str() == "__path__"
            && let Expr::Name(owner) = &*attribute.value
        {
            self.imported(owner.id.as_str(), scope)
        } else {
            return Folding::any_string();
        };
        if anchored.start.is_none() {
            return Folding::any_string();
        }
        self.text(anchored, ".")
    }

    /// Returns the value of the name `name`, read in the scope at `scope`.
    fn name(&mut self, name: &'a str, scope: usize, depth: usize) -> Folding {
        match name {
            "__name__" | "__package__" => {
                if !self.scopes.given(scope, name) {
                    return Folding::anything();
                }
                return if name == "__name__" {
                    Folding::anchored(Start::Module)
                } else {
                    // `__package__` is `None` where the file runs as a
                    // script: no `str`.
                    Folding {
                        text: false,
                        ..Folding::anchored(Start::Package)
                    }
                };
            }
            _ => {}
        }
        let Some(name) = self.scopes.named(scope, name) else {
            return Folding::anything();
        };
        match self.scopes.lookup(scope, &name) {
            Found::In(binder) => self.bound(binder, &name, depth),
            Found::Class(body, module) => {
                let read = self.bound(body, &name, depth);
                let before = match module {
                    Some(module) => self.bound(module, &name, depth),
                    None if before_the_file(&name) => Folding::anything(),
                    None => return read,
                };
                read.or(before, &mut self.fuel)
            }
            Found::Unbound | Found::Unknown => Folding::anything(),
        }
    }

    /// Returns the value of the name `name` as the scope at `binder` binds
    /// it: the join of its plain assignments' values, where it binds it in
    /// no other way.
    fn bound(&mut self, binder: usize, name: &Name<'a>, depth: usize) -> Folding {
        if self.scopes.unseen(binder) {
            return Folding::anything();
        }
        if binder == 0 && before_the_file(name) {
            return Folding::anything();
        }
        let key = (binder, name.clone());
        if let Some(known) = self.memo.get(&key) {
            return known.clone();
        }
        if self.open.contains(&key) {
            return Folding::anything();
        }
        let ways = self.scopes.ways(binder, name);
        let mut values = Vec::with_capacity(ways.len());
        for way in ways {
            match way {
                How::Plain(value) => values.push(*value),
                How::Import(_) | How::Other => return Folding::anything(),
            }
        }
        self.open.push(key.clone());
        let mut made: Option<Folding> = None;
        for value in values {
            let folded = self.fold(value, binder, depth);
            made = Some(match made {
                Some(made) => made.or(folded, &mut self.fuel),
                None => folded,
            });
        }
        self.open.pop();
        let made = made.unwrap_or_else(Folding::anything);
        self.memo.insert(key, made.clone());
        made
    }

    /// Returns how many strings the values of the names folded so far hold,
    /// and their bytes, each value counted once however many names share
    /// it: a copy of a value where a name reads another would count again.
    #[cfg(test)]
    #[expect(
        clippy::iter_over_hash_type,
        reason = "a sum of the values, which no order changes"
    )]
    pub(super) fn held(&self) -> (u64, u64) {
        let mut counted = std::collections::BTreeSet::new();
        let (mut strings, mut bytes) = (0, 0);
        for folding in self.memo.values() {
            if counted.insert(std::rc::Rc::as_ptr(&folding.rest).addr()) {
                let texts: Vec<&str> = match folding.rest.shape() {
                    fold::Shape::Exact(text) => vec![text],
                    fold::Shape::Several(many) => many.iter().map(String::as_str).collect(),
                    fold::Shape::Open { prefix, suffix } => vec![prefix, suffix],
                    fold::Shape::Nothing | fold::Shape::Anything => Vec::new(),
                };
                strings += texts.len() as u64;
                bytes += texts.iter().map(|text| text.len() as u64).sum::<u64>();
            }
        }
        (strings, bytes)
    }
}

/// Returns whether the module holds `name` before its first statement: a
/// builtin, or a name such as `__file__` that its place gives. A module that
/// binds such a name may read it before it does, and gets Python's.
pub(super) fn before_the_file(name: &str) -> bool {
    (name.len() > 4 && name.starts_with("__") && name.ends_with("__"))
        || super::builtins::BUILTINS.binary_search(&name).is_ok()
}
