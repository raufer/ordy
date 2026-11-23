// SPDX-License-Identifier: MIT OR Apache-2.0
//! Goes through a module's statements, at any depth, in the order written,
//! with the bodies and the guards that each stands in.

use std::collections::BTreeMap;

use facts::{Clause, Definition, Guard, Import, Names, Within};
use ruff_python_ast::visitor::Visitor;
use ruff_python_ast::{
    ExceptHandler, Expr, Stmt, StmtAugAssign, StmtClassDef, StmtFor, StmtFunctionDef, StmtIf,
    StmtMatch, StmtTry, StmtWith,
};

use crate::text::Lines;

/// Holds what a module's statements say: what `facts::Facts` holds after
/// its header.
#[derive(Default)]
pub(crate) struct Read {
    /// Each definition, in the order written.
    pub(crate) definitions: Vec<Definition>,
    /// Each import, in the order written.
    pub(crate) imports: Vec<Import>,
    /// Each statement that changes `__lazy_modules__`, in the order written.
    pub(crate) lazy_modules: Vec<Names>,
    /// Each statement that changes `__all__`, in the order written.
    pub(crate) all: Vec<Names>,
}

/// The reading of one module: where it stands, and what it has found.
pub(super) struct Walk<'a> {
    /// The lines of the module's text.
    pub(super) lines: &'a Lines<'a>,
    /// The bodies and the guards around the statement being read, from the
    /// outside in.
    pub(super) within: Vec<Within>,
    /// How many of them are bodies.
    pub(super) bodies: usize,
    /// How many of them are bodies of functions or methods: none, where the
    /// statement runs while its module loads, as the text reads.
    pub(super) deferred: usize,
    /// Each name that an import read so far binds to `TYPE_CHECKING` with
    /// `as`.
    pub(super) checking: Vec<&'a str>,
    /// For each name that an import read so far binds, outside every
    /// function, the places of those imports in the list of imports.
    pub(super) bound: BTreeMap<&'a str, Vec<usize>>,
    /// The names that the comprehensions being read bind for themselves.
    pub(super) own: Vec<&'a str>,
    /// What the statements read so far say.
    pub(super) found: Read,
}

/// Returns what `statements`, a module's, say, with each place read from
/// `lines`.
pub(crate) fn read<'a>(statements: &'a [Stmt], lines: &'a Lines<'a>) -> Read {
    let mut walk = Walk {
        lines,
        within: Vec::new(),
        bodies: 0,
        deferred: 0,
        checking: Vec::new(),
        bound: BTreeMap::new(),
        own: Vec::new(),
        found: Read::default(),
    };
    walk.body(statements);
    walk.found
}

impl<'a> Walk<'a> {
    /// Reads each of `statements`, in the order written.
    fn body(&mut self, statements: &'a [Stmt]) {
        for statement in statements {
            self.statement(statement);
        }
    }

    /// Reads `statements` as standing in `guard`.
    fn guarded(&mut self, guard: Guard, statements: &'a [Stmt]) {
        self.within.push(Within::Guard(guard));
        self.body(statements);
        self.within.pop();
    }

    /// Reads the uses in `expression`, where it runs while the module loads.
    pub(super) fn loaded(&mut self, expression: &'a Expr) {
        if self.deferred == 0 {
            self.visit_expr(expression);
        }
    }

    /// Reads the uses in `expression`, if there is one.
    fn loaded_if(&mut self, expression: Option<&'a Expr>) {
        if let Some(expression) = expression {
            self.loaded(expression);
        }
    }

    /// Reads one statement, and those that it holds.
    fn statement(&mut self, statement: &'a Stmt) {
        match statement {
            Stmt::FunctionDef(function) => self.function(function),
            Stmt::ClassDef(class) => self.class(class),
            Stmt::If(branches) => self.branches(branches),
            Stmt::Try(attempt) => self.attempt(attempt),
            Stmt::With(with) => self.with(with),
            Stmt::For(each) => self.each(each),
            Stmt::While(during) => {
                self.loaded(&during.test);
                self.guarded(Guard::While, &during.body);
                self.guarded(Guard::While, &during.orelse);
            }
            Stmt::Match(matched) => self.matched(matched),
            Stmt::Import(import) => self.import(import),
            Stmt::ImportFrom(import) => self.import_from(import),
            Stmt::Assign(assign) => {
                for target in &assign.targets {
                    self.binds(target);
                    self.loaded(target);
                }
                self.loaded(&assign.value);
                self.assigned(assign);
            }
            Stmt::AugAssign(assign) => self.augmented(assign),
            Stmt::AnnAssign(assign) => {
                if assign.value.is_some() {
                    self.binds(&assign.target);
                }
                self.loaded(&assign.target);
                self.loaded_if(assign.value.as_deref());
                self.annotated(assign);
            }
            Stmt::Delete(delete) => {
                for target in &delete.targets {
                    self.loaded(target);
                    self.deleted(target, delete);
                }
            }
            Stmt::Expr(expression) => {
                self.loaded(&expression.value);
                self.called(expression);
            }
            Stmt::Return(returned) => self.loaded_if(returned.value.as_deref()),
            Stmt::Raise(raised) => {
                self.loaded_if(raised.exc.as_deref());
                self.loaded_if(raised.cause.as_deref());
            }
            Stmt::Assert(asserted) => {
                self.loaded(&asserted.test);
                self.loaded_if(asserted.msg.as_deref());
            }
            // The value of a `type` alias is read when it is asked for, and
            // not while the module loads; the rest hold no expression.
            Stmt::TypeAlias(_)
            | Stmt::Global(_)
            | Stmt::Nonlocal(_)
            | Stmt::Pass(_)
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::IpyEscapeCommand(_) => {}
        }
    }

    /// Reads a `def`: its name, what runs where it stands (its decorators
    /// and its defaults, and neither its annotations nor its type
    /// parameters), then its body, which runs when it is called.
    fn function(&mut self, function: &'a StmtFunctionDef) {
        self.defines(facts::Defined::Function, &function.name);
        if self.deferred == 0 {
            for decorator in &function.decorator_list {
                self.visit_expr(&decorator.expression);
            }
            self.visit_parameters(&function.parameters);
        }
        self.within.push(Within::Body(self.body_of(&function.name)));
        self.bodies += 1;
        self.deferred += 1;
        self.body(&function.body);
        self.deferred -= 1;
        self.bodies -= 1;
        self.within.pop();
    }

    /// Reads a `class`: its name, its decorators and its bases, and then
    /// its body, which runs where the statement stands.
    fn class(&mut self, class: &'a StmtClassDef) {
        self.defines(facts::Defined::Class, &class.name);
        if self.deferred == 0 {
            for decorator in &class.decorator_list {
                self.visit_expr(&decorator.expression);
            }
            if let Some(arguments) = &class.arguments {
                self.visit_arguments(arguments);
            }
        }
        let name = class.name.id.to_string();
        self.within.push(Within::Body(facts::Body::Class { name }));
        self.bodies += 1;
        self.body(&class.body);
        self.bodies -= 1;
        self.within.pop();
    }

    /// Reads an `if` statement: each branch in its own guard.
    fn branches(&mut self, branches: &'a StmtIf) {
        self.loaded(&branches.test);
        let guard = self.tested(&branches.test);
        self.guarded(guard, &branches.body);
        for clause in &branches.elif_else_clauses {
            let guard = match &clause.test {
                Some(test) => {
                    self.loaded(test);
                    self.tested(test)
                }
                None => Guard::If,
            };
            self.guarded(guard, &clause.body);
        }
    }

    /// Reads a `try` statement: each clause in its own guard, with whether
    /// the statement has a `finally`.
    fn attempt(&mut self, attempt: &'a StmtTry) {
        let finally = !attempt.finalbody.is_empty();
        self.guarded(Guard::Try(Clause::Try { finally }), &attempt.body);
        for handler in &attempt.handlers {
            let ExceptHandler::ExceptHandler(handler) = handler;
            self.loaded_if(handler.type_.as_deref());
            self.guarded(Guard::Try(Clause::Except { finally }), &handler.body);
        }
        self.guarded(Guard::Try(Clause::Else { finally }), &attempt.orelse);
        self.guarded(Guard::Try(Clause::Finally), &attempt.finalbody);
    }

    /// Reads a `with` statement.
    fn with(&mut self, with: &'a StmtWith) {
        for item in &with.items {
            self.loaded(&item.context_expr);
            self.loaded_if(item.optional_vars.as_deref());
        }
        self.guarded(Guard::With, &with.body);
    }

    /// Reads a `for` statement: its body and its `else` in one guard.
    fn each(&mut self, each: &'a StmtFor) {
        self.loaded(&each.target);
        self.loaded(&each.iter);
        self.guarded(Guard::For, &each.body);
        self.guarded(Guard::For, &each.orelse);
    }

    /// Reads a `match` statement: each `case` block in its own guard.
    fn matched(&mut self, matched: &'a StmtMatch) {
        self.loaded(&matched.subject);
        for case in &matched.cases {
            if self.deferred == 0 {
                self.visit_pattern(&case.pattern);
            }
            self.loaded_if(case.guard.as_deref());
            self.guarded(Guard::Match, &case.body);
        }
    }

    /// Reads an augmented assignment, which reads its target before it
    /// binds it: a name that it augments is used there.
    fn augmented(&mut self, assign: &'a StmtAugAssign) {
        self.binds(&assign.target);
        if self.deferred == 0 {
            if let Expr::Name(name) = &*assign.target {
                self.used(name.id.as_str(), name.range.start().to_usize());
            } else {
                self.visit_expr(&assign.target);
            }
            self.visit_expr(&assign.value);
        }
        self.augments(assign);
    }
}
