// SPDX-License-Identifier: MIT OR Apache-2.0
//! Goes through every expression of a statement, by a list of steps and no
//! call of itself, for the computed strings to fold, the scopes of
//! `lambda`s and comprehensions, the names that they and `:=` bind, and
//! the reads that may bind names where the text does not say, which
//! `unseen.rs` judges.
//!
//! A computed string is what `candidate.rs` says. One is folded where it is no
//! operand of another: a side of `+` or `%`, a field of an f-string, an
//! argument of `.format`, `.join` or `str`, an item of the tuple or the
//! list that `.join` reads or of the tuple after `%`, or a branch of a
//! conditional that is one of these; and where the text written before
//! its first computed part reads as the start of a dotted name.

use ruff_python_ast::{
    Comprehension, Expr, ExprAttribute, ExprCall, ExprContext, ExprLambda, FStringPartRef,
    InterpolatedStringElement, InterpolatedStringElements, Operator, Pattern,
};

use super::called::{callee, given};
use super::candidate::{computed, head, start};
use super::gather::Gather;
use super::kept::begins;
use super::scopes::{How, Kind};
use super::unseen::Through;

/// Where an expression stands among the operands of computed strings.
#[derive(Clone, Copy)]
pub(super) struct At {
    /// Whether it is an operand of a computed string, which folds it.
    operand: bool,
    /// Whether it is a side of a `+` or a `%`.
    side: bool,
}

/// An expression that is neither an operand nor a side.
const FREE: At = At {
    operand: false,
    side: false,
};

/// One step of going through expressions.
pub(super) enum Step<'a> {
    /// Go through an expression, read in a scope, standing where it does.
    Look(&'a Expr, usize, At),
    /// Go through the fields of an f-string or a t-string, or of a format;
    /// each field's expression stands where it says.
    Fields(&'a InterpolatedStringElements, usize, At),
    /// Bind the names of a target other than a plain assignment's, and go
    /// through what it reads.
    Target(&'a Expr, usize),
    /// Go through a pattern of a `case`.
    Pattern(&'a Pattern, usize),
}

impl<'a> Gather<'a> {
    /// Goes through `expression`, read in the scope at `scope`.
    pub(super) fn expression(&mut self, expression: &'a Expr, scope: usize) {
        self.steps.push(Step::Look(expression, scope, FREE));
        self.run();
    }

    /// Takes each step that waits, until none waits.
    pub(super) fn run(&mut self) {
        while let Some(step) = self.steps.pop() {
            match step {
                Step::Look(expression, scope, at) => self.look(expression, scope, at),
                Step::Fields(fields, scope, at) => {
                    for field in fields {
                        if let InterpolatedStringElement::Interpolation(field) = field {
                            self.steps.push(Step::Look(&field.expression, scope, at));
                            if let Some(format) = &field.format_spec {
                                self.steps.push(Step::Fields(&format.elements, scope, FREE));
                            }
                        }
                    }
                }
                Step::Target(target, scope) => self.bound(target, scope),
                Step::Pattern(pattern, scope) => self.pattern(pattern, scope),
            }
        }
    }

    /// Adds a step for each of `expressions`.
    fn push(&mut self, expressions: impl IntoIterator<Item = &'a Expr>, scope: usize, at: At) {
        self.steps.extend(
            expressions
                .into_iter()
                .map(|expression| Step::Look(expression, scope, at)),
        );
    }

    /// Goes through one expression: keeps it where it is a computed string
    /// to fold, and adds a step for each part, an operand of a computed
    /// string standing as one.
    fn look(&mut self, expression: &'a Expr, scope: usize, at: At) {
        // A side of a `+` or a `%` that is no operand stands in one that is
        // not computed, and so is not computed either.
        let computed = !at.side && computed(expression);
        if computed && !at.operand && begins(&head(expression)) {
            self.candidates.push((start(expression), expression, scope));
        }
        let through = At {
            operand: computed || at.operand,
            side: false,
        };
        if let Expr::BinOp(operation) = expression {
            let joins = matches!(operation.op, Operator::Add | Operator::Mod);
            let side = At {
                operand: through.operand && joins,
                side: joins,
            };
            let right = &*operation.right;
            if let Expr::Tuple(items) = right
                && through.operand
                && operation.op == Operator::Mod
            {
                self.push(&items.elts, scope, through);
            } else {
                self.push([right], scope, side);
            }
            self.push([&*operation.left], scope, side);
        } else if let Expr::Call(call) = expression {
            self.call(call, scope, through);
        } else if let Expr::FString(text) = expression {
            for part in &text.value {
                if let FStringPartRef::FString(text) = part {
                    self.steps
                        .push(Step::Fields(&text.elements, scope, through));
                }
            }
        } else if let Expr::If(either) = expression {
            let branch = At {
                operand: at.operand,
                side: false,
            };
            self.push([&*either.body, &*either.orelse], scope, branch);
            self.push([&*either.test], scope, FREE);
        } else {
            self.parts(expression, scope);
        }
    }

    /// Adds a step for each part of an expression that no computed string
    /// folds, each standing free. Every kind of expression is named, so
    /// that a kind that another version of the parser adds stops the build
    /// here; the four that `look` reads take no step here.
    fn parts(&mut self, expression: &'a Expr, scope: usize) {
        match expression {
            Expr::Named(named) => {
                if let Expr::Name(name) = &*named.target {
                    self.walrus(name.id.as_str(), scope);
                }
                self.push([&*named.value], scope, FREE);
            }
            Expr::Lambda(lambda) => self.lambda(lambda, scope),
            Expr::ListComp(list) => {
                self.comprehension(&list.generators, [Some(&*list.elt), None], scope);
            }
            Expr::SetComp(set) => {
                self.comprehension(&set.generators, [Some(&*set.elt), None], scope);
            }
            Expr::Generator(generator) => {
                self.comprehension(&generator.generators, [Some(&*generator.elt), None], scope);
            }
            Expr::DictComp(dict) => {
                self.comprehension(
                    &dict.generators,
                    [dict.key.as_deref(), Some(&*dict.value)],
                    scope,
                );
            }
            Expr::TString(text) => {
                for text in &text.value {
                    self.steps.push(Step::Fields(&text.elements, scope, FREE));
                }
            }
            Expr::Name(name) => {
                if matches!(name.ctx, ExprContext::Load) {
                    self.writes.name(name.id.as_str());
                }
            }
            Expr::Dict(dict) => {
                for item in &dict.items {
                    self.push(item.key.as_ref(), scope, FREE);
                    self.push([&item.value], scope, FREE);
                }
            }
            Expr::BoolOp(joined) => self.push(&joined.values, scope, FREE),
            Expr::UnaryOp(unary) => self.push([&*unary.operand], scope, FREE),
            Expr::Set(set) => self.push(&set.elts, scope, FREE),
            Expr::List(list) => self.push(&list.elts, scope, FREE),
            Expr::Tuple(tuple) => self.push(&tuple.elts, scope, FREE),
            Expr::Await(awaited) => self.push([&*awaited.value], scope, FREE),
            Expr::Yield(yielded) => self.push(yielded.value.as_deref(), scope, FREE),
            Expr::YieldFrom(yielded) => self.push([&*yielded.value], scope, FREE),
            Expr::Compare(compared) => self.push(&compared.operands, scope, FREE),
            Expr::Attribute(attribute) => self.attribute(attribute, scope),
            Expr::Subscript(item) => self.push([&*item.value, &*item.slice], scope, FREE),
            Expr::Starred(starred) => self.push([&*starred.value], scope, FREE),
            Expr::Slice(slice) => {
                let parts = [&slice.lower, &slice.upper, &slice.step];
                self.push(
                    parts.into_iter().filter_map(|part| part.as_deref()),
                    scope,
                    FREE,
                );
            }
            Expr::BinOp(_)
            | Expr::Call(_)
            | Expr::FString(_)
            | Expr::If(_)
            | Expr::StringLiteral(_)
            | Expr::BytesLiteral(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::IpyEscapeCommand(_) => {}
        }
    }

    /// Adds the steps of a call: its arguments are operands where it is
    /// `.format`, `.join` or `str` and `through` says that it folds them. A
    /// call of `exec` or `eval` given a namespace of its own binds none of
    /// the module's names; any other reads the name, which may.
    fn call(&mut self, call: &'a ExprCall, scope: usize, through: At) {
        if let Some((callee, _)) = callee(call) {
            let argument = given(call, callee);
            if argument.expression().is_some() {
                self.arguments
                    .push((call.range_start.to_u32(), argument, scope));
            }
        }
        let arguments = &call.arguments;
        let values = arguments.keywords.iter().map(|keyword| &keyword.value);
        let function = &*call.func;
        if let Expr::Attribute(method) = function
            && matches!(method.attr.id.as_str(), "format" | "join")
        {
            let joins = through.operand && method.attr.id.as_str() == "join";
            let items = match &*arguments.args {
                [Expr::Tuple(items)] if joins => Some(&items.elts),
                [Expr::List(items)] if joins => Some(&items.elts),
                _ => None,
            };
            match items {
                Some(items) => self.push(items, scope, through),
                None => self.push(&arguments.args, scope, through),
            }
            self.push(values, scope, through);
            self.push([&*method.value], scope, through);
            return;
        }
        let (called, owner) = if let Expr::Name(called) = function {
            (called.id.as_str(), None)
        } else if let Expr::Attribute(attribute) = function {
            (attribute.attr.id.as_str(), Some(&*attribute.value))
        } else {
            ("", None)
        };
        let folds = owner.is_none() && called == "str";
        let given = if folds { through } else { FREE };
        self.push(&arguments.args, scope, given);
        self.push(values, scope, given);
        if owner.is_none()
            && matches!(called, "setattr" | "delattr")
            && let Some((module, through)) = arguments.args.first().and_then(given_module)
        {
            self.writes.module(module, through);
        }
        let namespaced = matches!(called, "exec" | "eval") && namespaced(call);
        if !folds && !namespaced {
            self.push([function], scope, FREE);
        } else if let Some(owner) = owner {
            self.push([owner], scope, FREE);
        }
    }

    /// Adds the step of an attribute, and keeps it where it may write a
    /// module's names: read on a frame or a function, or assigned, deleted
    /// or its `__dict__` read on a module that `sys.modules` gives.
    fn attribute(&mut self, attribute: &'a ExprAttribute, scope: usize) {
        let owner = if let Expr::Name(owner) = &*attribute.value {
            Some(owner.id.as_str())
        } else {
            None
        };
        let attr = attribute.attr.id.as_str();
        self.writes.attribute(owner, attr);
        let writes = !matches!(attribute.ctx, ExprContext::Load) || attr == "__dict__";
        if writes && let Some((owner, through)) = given_module(&attribute.value) {
            self.writes.module(owner, through);
        }
        self.push([&*attribute.value], scope, FREE);
    }

    /// Binds `name`, which `:=` binds in the scope at `scope`: in the
    /// nearest scope around that is no comprehension's.
    fn walrus(&mut self, name: &'a str, scope: usize) {
        let mut binder = scope;
        while let Some(here) = self.scopes.get(binder)
            && here.kind == Kind::Comprehension
        {
            binder = here.parent.unwrap_or(0);
        }
        self.bind(binder, name, How::Other);
    }

    /// Adds the steps of a `lambda`: its defaults are read in the scope at
    /// `scope`, and its body in a scope of its own, where each parameter
    /// binds.
    fn lambda(&mut self, lambda: &'a ExprLambda, scope: usize) {
        let inner = self.open(Kind::Function, scope);
        if let Some(parameters) = &lambda.parameters {
            for parameter in &**parameters {
                self.push(parameter.default(), scope, FREE);
                self.bind(inner, parameter.name().id.as_str(), How::Other);
            }
        }
        self.push([&*lambda.body], inner, FREE);
    }

    /// Adds the steps of a comprehension: its first iterable is read in the
    /// scope at `scope`; its targets bind, and the rest is read, in a scope
    /// of its own.
    fn comprehension(
        &mut self,
        generators: &'a [Comprehension],
        elements: [Option<&'a Expr>; 2],
        scope: usize,
    ) {
        let inner = self.open(Kind::Comprehension, scope);
        self.push(elements.into_iter().flatten(), inner, FREE);
        for (at, generator) in generators.iter().enumerate() {
            let reads = if at == 0 { scope } else { inner };
            self.push([&generator.iter], reads, FREE);
            self.steps.push(Step::Target(&generator.target, inner));
            self.push(&generator.ifs, inner, FREE);
        }
    }

    /// Binds each name of `target`, and adds a step for what it reads.
    fn bound(&mut self, target: &'a Expr, scope: usize) {
        if let Expr::Name(name) = target {
            self.bind(scope, name.id.as_str(), How::Other);
        } else if let Expr::Tuple(items) = target {
            self.steps
                .extend(items.elts.iter().map(|item| Step::Target(item, scope)));
        } else if let Expr::List(items) = target {
            self.steps
                .extend(items.elts.iter().map(|item| Step::Target(item, scope)));
        } else if let Expr::Starred(starred) = target {
            self.steps.push(Step::Target(&starred.value, scope));
        } else {
            self.steps.push(Step::Look(target, scope, FREE));
        }
    }

    /// Binds each name that `pattern` captures, and adds a step for each
    /// expression that it compares with and each pattern inside it.
    fn pattern(&mut self, pattern: &'a Pattern, scope: usize) {
        let mut captures = None;
        match pattern {
            Pattern::MatchValue(value) => self.push([&*value.value], scope, FREE),
            Pattern::MatchSingleton(_) => {}
            Pattern::MatchSequence(sequence) => {
                self.steps.extend(
                    sequence
                        .patterns
                        .iter()
                        .map(|inner| Step::Pattern(inner, scope)),
                );
            }
            Pattern::MatchMapping(mapping) => {
                self.push(&mapping.keys, scope, FREE);
                self.steps.extend(
                    mapping
                        .patterns
                        .iter()
                        .map(|inner| Step::Pattern(inner, scope)),
                );
                captures = mapping.rest.as_ref();
            }
            Pattern::MatchClass(class) => {
                self.push([&*class.cls], scope, FREE);
                let arguments = &class.arguments;
                self.steps.extend(
                    arguments
                        .patterns
                        .iter()
                        .map(|inner| Step::Pattern(inner, scope)),
                );
                self.steps.extend(
                    arguments
                        .keywords
                        .iter()
                        .map(|keyword| Step::Pattern(&keyword.pattern, scope)),
                );
            }
            Pattern::MatchStar(star) => captures = star.name.as_ref(),
            Pattern::MatchAs(named) => {
                if let Some(inner) = &named.pattern {
                    self.steps.push(Step::Pattern(inner, scope));
                }
                captures = named.name.as_ref();
            }
            Pattern::MatchOr(either) => {
                self.steps.extend(
                    either
                        .patterns
                        .iter()
                        .map(|inner| Step::Pattern(inner, scope)),
                );
            }
        }
        if let Some(name) = captures {
            self.bind(scope, name.id.as_str(), How::Other);
        }
    }
}

/// Returns whether a call of `exec` or `eval` gives the code a namespace of
/// its own: a dict built in place, a display or a comprehension, as its
/// second argument or as `globals=`. `None`, a name or any other argument
/// may be the module's own namespace, and so is none.
fn namespaced(call: &ExprCall) -> bool {
    let arguments = &call.arguments;
    if arguments.args.iter().any(Expr::is_starred_expr) {
        return false;
    }
    let globals = arguments.args.get(1).or_else(|| {
        arguments
            .keywords
            .iter()
            .find(|keyword| {
                keyword
                    .arg
                    .as_ref()
                    .is_some_and(|name| name.id.as_str() == "globals")
            })
            .map(|keyword| &keyword.value)
    });
    globals.is_some_and(|globals| matches!(globals, Expr::Dict(_) | Expr::DictComp(_)))
}

/// Returns the name on which `sys.modules` is read where `expression` is a
/// module that the mapping gives, by a subscript or `.get(…)`, with what the
/// name may be: `sys`, whose `modules` it reads, or the mapping itself.
fn given_module(expression: &Expr) -> Option<(&str, Through)> {
    let mapping = if let Expr::Subscript(item) = expression {
        &*item.value
    } else if let Expr::Call(call) = expression
        && let Expr::Attribute(method) = &*call.func
        && method.attr.id.as_str() == "get"
    {
        &*method.value
    } else {
        return None;
    };
    if let Expr::Attribute(modules) = mapping
        && modules.attr.id.as_str() == "modules"
        && let Expr::Name(owner) = &*modules.value
    {
        return Some((owner.id.as_str(), Through::System));
    }
    if let Expr::Name(mapping) = mapping {
        return Some((mapping.id.as_str(), Through::Modules));
    }
    None
}
