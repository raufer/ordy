// SPDX-License-Identifier: MIT OR Apache-2.0
//! Goes through a module's statements once, at any depth, for its scopes,
//! the way each binds each name, and the computed strings to fold, which
//! `expressions.rs` finds in every expression.
//!
//! What a statement evaluates where it stands, its decorators, its
//! defaults, its annotations and a class's bases, is read in the scope
//! around it; its body in its own. A definition's type parameters have a
//! scope of their own around it.

use std::collections::HashMap;

use facts::ImportText;
use ruff_python_ast::{
    Alias, ExceptHandler, Expr, MatchCase, Parameters, Stmt, StmtAnnAssign, StmtAssign,
    StmtClassDef, StmtFunctionDef, StmtImportFrom, StmtTry, StmtWith, TypeParam, TypeParams,
};

use super::expressions::Step;
use super::scopes::{How, Kind, Scope, Scopes};

/// A computed string to fold: where it starts, the expression, and the
/// scope that it is read in.
pub(super) type Candidate<'a> = (u32, &'a Expr, usize);

/// What going through a module's statements finds.
pub(super) struct Gather<'a> {
    /// The scopes so far, the module's first.
    pub(super) scopes: Vec<Scope<'a>>,
    /// Each binding so far: the scope, the name and how.
    pub(super) bindings: Vec<(usize, &'a str, How<'a>)>,
    /// The computed strings to fold, in the order met.
    pub(super) candidates: Vec<Candidate<'a>>,
    /// Whether the module's names may be bound where the text does not say.
    pub(super) opaque: bool,
    /// The steps that wait, of the expressions being gone through.
    pub(super) steps: Vec<Step<'a>>,
}

impl<'a> Gather<'a> {
    /// Returns what `statements`, a module's, hold.
    pub(super) fn module(statements: &'a [Stmt]) -> Self {
        let mut gather = Self {
            scopes: vec![Scope {
                kind: Kind::Module,
                parent: None,
                globals: Vec::new(),
                nonlocals: Vec::new(),
            }],
            bindings: Vec::new(),
            candidates: Vec::new(),
            opaque: false,
            steps: Vec::new(),
        };
        gather.body(statements, 0);
        gather
    }

    /// Returns the scopes and the bindings, indexed.
    pub(super) fn scopes(self) -> Scopes<'a> {
        let mut bindings: HashMap<(usize, &'a str), Vec<How<'a>>> = HashMap::new();
        for (scope, name, how) in self.bindings {
            bindings.entry((scope, name)).or_default().push(how);
        }
        Scopes {
            each: self.scopes,
            bindings,
            opaque: self.opaque,
        }
    }

    /// Opens a scope of `kind` inside the scope at `parent`, and returns
    /// its index.
    pub(super) fn open(&mut self, kind: Kind, parent: usize) -> usize {
        self.scopes.push(Scope {
            kind,
            parent: Some(parent),
            globals: Vec::new(),
            nonlocals: Vec::new(),
        });
        self.scopes.len() - 1
    }

    /// Keeps that the scope at `scope` binds `name` so. A name that the
    /// scope declares `global` is bound in the module's, and one that it
    /// declares `nonlocal` in an enclosing function's; there, neither is a
    /// plain assignment, and the second is bound so in each function
    /// around, of which one is the scope that it lands in.
    pub(super) fn bind(&mut self, scope: usize, name: &'a str, how: How<'a>) {
        let Some(here) = self.scopes.get(scope) else {
            return;
        };
        if scope != 0 && here.globals.contains(&name) {
            self.bindings.push((0, name, How::Other));
        } else if here.nonlocals.contains(&name) {
            let mut around = here.parent;
            while let Some(index) = around
                && let Some(found) = self.scopes.get(index)
                && found.kind != Kind::Module
            {
                if found.kind != Kind::Class {
                    self.bindings.push((index, name, How::Other));
                }
                around = found.parent;
            }
        } else {
            self.bindings.push((scope, name, how));
        }
    }

    /// Goes through each of `statements`, in the scope at `scope`.
    fn body(&mut self, statements: &'a [Stmt], scope: usize) {
        for statement in statements {
            self.statement(statement, scope);
        }
    }

    /// Goes through one statement, in the scope at `scope`. Every kind of
    /// statement is named, so that a kind that another version of the
    /// parser adds stops the build here.
    fn statement(&mut self, statement: &'a Stmt, scope: usize) {
        match statement {
            Stmt::FunctionDef(function) => self.function(function, scope),
            Stmt::ClassDef(class) => self.class(class, scope),
            Stmt::Return(returned) => self.maybe(returned.value.as_deref(), scope),
            Stmt::Delete(deleted) => self.each(deleted.targets.iter(), scope),
            Stmt::TypeAlias(alias) => {
                self.target(&alias.name, scope);
                let inner = self.parameters_of(alias.type_params.as_deref(), scope);
                self.expression(&alias.value, inner);
            }
            Stmt::Assign(assign) => self.assigned(assign, scope),
            Stmt::AugAssign(assign) => {
                self.target(&assign.target, scope);
                self.expression(&assign.value, scope);
            }
            Stmt::AnnAssign(assign) => self.annotated(assign, scope),
            Stmt::For(each) => {
                self.expression(&each.iter, scope);
                self.target(&each.target, scope);
                self.body(&each.body, scope);
                self.body(&each.orelse, scope);
            }
            Stmt::While(during) => {
                self.expression(&during.test, scope);
                self.body(&during.body, scope);
                self.body(&during.orelse, scope);
            }
            Stmt::If(branches) => {
                self.expression(&branches.test, scope);
                self.body(&branches.body, scope);
                for clause in &branches.elif_else_clauses {
                    self.maybe(clause.test.as_ref(), scope);
                    self.body(&clause.body, scope);
                }
            }
            Stmt::With(with) => self.with(with, scope),
            Stmt::Match(matched) => {
                self.expression(&matched.subject, scope);
                for case in &matched.cases {
                    self.case(case, scope);
                }
            }
            Stmt::Raise(raised) => {
                self.each(
                    [&raised.exc, &raised.cause]
                        .into_iter()
                        .filter_map(|part| part.as_deref()),
                    scope,
                );
            }
            Stmt::Try(attempt) => self.attempt(attempt, scope),
            Stmt::Assert(asserted) => {
                self.expression(&asserted.test, scope);
                self.maybe(asserted.msg.as_deref(), scope);
            }
            Stmt::Import(import) => {
                for alias in &import.names {
                    self.import(alias, scope);
                }
            }
            Stmt::ImportFrom(import) => self.import_from(import, scope),
            Stmt::Global(global) => {
                if let Some(here) = self.scopes.get_mut(scope) {
                    here.globals
                        .extend(global.names.iter().map(|name| name.id.as_str()));
                }
            }
            Stmt::Nonlocal(nonlocal) => {
                if let Some(here) = self.scopes.get_mut(scope) {
                    here.nonlocals
                        .extend(nonlocal.names.iter().map(|name| name.id.as_str()));
                }
            }
            Stmt::Expr(expression) => self.expression(&expression.value, scope),
            Stmt::Pass(_) | Stmt::Break(_) | Stmt::Continue(_) | Stmt::IpyEscapeCommand(_) => {}
        }
    }

    /// Goes through an assignment: each name that it assigns is a plain
    /// assignment of its value.
    fn assigned(&mut self, assign: &'a StmtAssign, scope: usize) {
        self.expression(&assign.value, scope);
        for target in &assign.targets {
            if let Expr::Name(name) = target {
                self.bind(scope, name.id.as_str(), How::Plain(&assign.value));
            } else {
                self.target(target, scope);
            }
        }
    }

    /// Goes through a `with` statement: each name after `as` binds.
    fn with(&mut self, with: &'a StmtWith, scope: usize) {
        for item in &with.items {
            self.expression(&item.context_expr, scope);
            if let Some(target) = &item.optional_vars {
                self.target(target, scope);
            }
        }
        self.body(&with.body, scope);
    }

    /// Goes through an annotated assignment: a name given a value is a plain
    /// assignment, and a name with none binds it in a function, where it
    /// is then the function's own, and nowhere else.
    fn annotated(&mut self, assign: &'a StmtAnnAssign, scope: usize) {
        self.expression(&assign.annotation, scope);
        self.maybe(assign.value.as_deref(), scope);
        let Expr::Name(name) = &*assign.target else {
            self.expression(&assign.target, scope);
            return;
        };
        if let Some(value) = assign.value.as_deref() {
            self.bind(scope, name.id.as_str(), How::Plain(value));
        } else if self
            .scopes
            .get(scope)
            .is_some_and(|here| matches!(here.kind, Kind::Function | Kind::Comprehension))
        {
            self.bind(scope, name.id.as_str(), How::Other);
        }
    }

    /// Goes through a `try` statement: each name of an `except` binds.
    fn attempt(&mut self, attempt: &'a StmtTry, scope: usize) {
        self.body(&attempt.body, scope);
        for handler in &attempt.handlers {
            let ExceptHandler::ExceptHandler(handler) = handler;
            self.maybe(handler.type_.as_deref(), scope);
            if let Some(name) = &handler.name {
                self.bind(scope, name.id.as_str(), How::Other);
            }
            self.body(&handler.body, scope);
        }
        self.body(&attempt.orelse, scope);
        self.body(&attempt.finalbody, scope);
    }

    /// Goes through one name of `import a.b as c, d`: the name that it binds
    /// is an import, as `walk/imports.rs` keeps one.
    fn import(&mut self, alias: &'a Alias, scope: usize) {
        let module = alias.name.id.as_str();
        let binds = ImportText::Module {
            module,
            alias: written_as(alias),
        };
        if let Some(name) = binds.binds().filter(|_| !module.is_empty()) {
            self.bind(scope, name, How::Import(alias.range.start().to_u32()));
        }
    }

    /// Goes through a `case` block: the names that its pattern captures
    /// bind.
    fn case(&mut self, case: &'a MatchCase, scope: usize) {
        self.steps.push(Step::Pattern(&case.pattern, scope));
        self.run();
        self.maybe(case.guard.as_deref(), scope);
        self.body(&case.body, scope);
    }

    /// Goes through `from a import b`: each name that it binds is an
    /// import, as `walk/imports.rs` keeps one; a star may bind any name of
    /// the module. A statement that writes no origin, which the grammar
    /// refuses, binds nothing.
    fn import_from(&mut self, import: &'a StmtImportFrom, scope: usize) {
        let written = import
            .module
            .as_ref()
            .is_some_and(|module| !module.id.is_empty());
        if import.level == 0 && !written {
            return;
        }
        for alias in &import.names {
            let name = alias.name.id.as_str();
            if name == "*" {
                self.opaque = true;
            } else if !name.is_empty() {
                let binds = ImportText::Name {
                    name,
                    alias: written_as(alias),
                }
                .binds();
                if let Some(bound) = binds {
                    self.bind(scope, bound, How::Import(alias.range.start().to_u32()));
                }
            }
        }
    }

    /// Goes through a `def`: what it evaluates where it stands, and then
    /// its body in a scope of its own, where each parameter is bound.
    fn function(&mut self, function: &'a StmtFunctionDef, scope: usize) {
        for decorator in &function.decorator_list {
            self.expression(&decorator.expression, scope);
        }
        let around = self.parameters_of(function.type_params.as_deref(), scope);
        self.signature(&function.parameters, scope, around);
        self.maybe(function.returns.as_deref(), around);
        self.bind(scope, function.name.id.as_str(), How::Other);
        let inner = self.open(Kind::Function, around);
        self.parameters(&function.parameters, inner);
        self.body(&function.body, inner);
    }

    /// Goes through a `class`: what it evaluates where it stands, and then
    /// its body in a scope of its own.
    fn class(&mut self, class: &'a StmtClassDef, scope: usize) {
        for decorator in &class.decorator_list {
            self.expression(&decorator.expression, scope);
        }
        let around = self.parameters_of(class.type_params.as_deref(), scope);
        if let Some(arguments) = &class.arguments {
            self.each(arguments.args.iter(), around);
            self.each(
                arguments.keywords.iter().map(|keyword| &keyword.value),
                around,
            );
        }
        self.bind(scope, class.name.id.as_str(), How::Other);
        let inner = self.open(Kind::Class, around);
        self.body(&class.body, inner);
    }

    /// Goes through the defaults of `parameters`, in the scope at `scope`,
    /// and their annotations, in the scope at `annotated`.
    pub(super) fn signature(&mut self, parameters: &'a Parameters, scope: usize, annotated: usize) {
        for parameter in parameters {
            self.maybe(parameter.default(), scope);
            self.maybe(parameter.annotation(), annotated);
        }
    }

    /// Binds each parameter of `parameters` in the scope at `scope`.
    pub(super) fn parameters(&mut self, parameters: &'a Parameters, scope: usize) {
        for parameter in parameters {
            self.bind(scope, parameter.name().id.as_str(), How::Other);
        }
    }

    /// Returns the scope of a definition's type parameters, opened inside
    /// the scope at `scope` where it has some, each bound there with its
    /// bound and its default gone through; and `scope` where it has none.
    fn parameters_of(&mut self, parameters: Option<&'a TypeParams>, scope: usize) -> usize {
        let Some(parameters) = parameters else {
            return scope;
        };
        let inner = self.open(Kind::Annotation, scope);
        for parameter in &parameters.type_params {
            let (name, bound, default) = match parameter {
                TypeParam::TypeVar(variable) => (
                    &variable.name,
                    variable.bound.as_deref(),
                    variable.default.as_deref(),
                ),
                TypeParam::TypeVarTuple(variables) => {
                    (&variables.name, None, variables.default.as_deref())
                }
                TypeParam::ParamSpec(specification) => {
                    (&specification.name, None, specification.default.as_deref())
                }
            };
            self.bind(inner, name.id.as_str(), How::Other);
            self.maybe(bound, inner);
            self.maybe(default, inner);
        }
        inner
    }

    /// Goes through `expression`, if there is one.
    fn maybe(&mut self, expression: Option<&'a Expr>, scope: usize) {
        if let Some(expression) = expression {
            self.expression(expression, scope);
        }
    }

    /// Goes through each of `expressions`.
    fn each(&mut self, expressions: impl Iterator<Item = &'a Expr>, scope: usize) {
        for expression in expressions {
            self.expression(expression, scope);
        }
    }

    /// Binds each name that `target`, a target of an assignment other than
    /// a plain one, binds, and goes through what it reads.
    fn target(&mut self, target: &'a Expr, scope: usize) {
        self.steps.push(Step::Target(target, scope));
        self.run();
    }
}

/// Returns the name that `as` gives `alias`, if its statement writes one.
fn written_as(alias: &Alias) -> Option<&str> {
    alias.asname.as_ref().map(|name| name.id.as_str())
}
