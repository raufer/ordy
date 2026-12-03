// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads pytest's fixtures and what requests one, as the text writes them;
//! which of them pytest collects, by a file's path and its configuration,
//! is not read here.
//!
//! A fixture is a `def`, at any depth, among whose decorators one is called
//! `fixture`: a plain name or an attribute of that name, called or bare
//! (`@pytest.fixture`, `@fixture(name="db")`, `@pt.fixture` after `import
//! pytest as pt`), or is a plain name that a `from pytest import fixture as
//! …` of the file binds, at any depth (`@fx`), the first such one counting.
//! What the name refers to where the decorator stands is not followed.
//! Its options are read from that call's keywords: `name` as a string
//! literal or computed, `autouse` as `True`, `False` or computed, and any
//! `**` as options that the text does not give. The body of a fixture is
//! always among the enclosures.
//!
//! A request is one of three. A named parameter (positional-only,
//! positional or keyword-only; neither `*args` nor `**kwargs`, nor a
//! `lambda`'s), with whether it has a default, standing in its function's
//! body; it is kept for a `def` that pytest could collect or call, one
//! whose enclosing bodies are classes alone, under any guards, and for any
//! fixture, and not for a function nested in a function. A call whose
//! called name is `usefixtures`, with the string literals among its
//! positional arguments and whether they are all that it gives. And a call
//! whose called name is `getfixturevalue`, by its first positional argument
//! where that is a string literal, and as computed otherwise. A called
//! name is the last name of what is called, as written; the whole of it is
//! kept where it is a plain chain.

use facts::{Autouse, Extent, Fixture, FixtureName, FixtureValue, Request, Requested, Within};
use ruff_python_ast::{AnyParameterRef, Decorator, Expr, ExprCall, StmtFunctionDef};

use super::chains::plain;
use super::shape::{Shape, shape};
use super::statements::Walk;

/// What a fixture's decorator says of it.
struct Declared {
    /// The decorator as written, where it is a plain chain.
    decorator: Option<String>,
    /// The name that tests request it by.
    name: FixtureName,
    /// Whether it runs for every test that it reaches.
    autouse: Autouse,
    /// Whether the call's keywords are all that it gives.
    options: Extent,
}

/// Returns the last name of what `called` is, where it is a name or an
/// attribute.
fn called_name(called: &Expr) -> Option<&str> {
    match shape(called) {
        Shape::Name(name) => Some(name.id.as_str()),
        Shape::Attribute(attribute) => Some(attribute.attr.id.as_str()),
        Shape::Item(_)
        | Shape::Call(_)
        | Shape::Text(_)
        | Shape::Several(_)
        | Shape::Set(_)
        | Shape::Starred(_)
        | Shape::Joined(_)
        | Shape::Other => None,
    }
}

/// Returns what the first of `decorators` called `fixture`, or called by a
/// name among `fixtures`, says, and nothing where none is.
fn declared(decorators: &[Decorator], fixtures: &[String]) -> Option<Declared> {
    decorators.iter().find_map(|decorator| {
        let (target, call) = if let Expr::Call(call) = &decorator.expression {
            (&*call.func, Some(call))
        } else {
            (&decorator.expression, None)
        };
        let called = called_name(target)?;
        let fixture = called == "fixture"
            || matches!(target, Expr::Name(_))
                && fixtures
                    .binary_search_by(|name| name.as_str().cmp(called))
                    .is_ok();
        fixture.then(|| {
            let mut declared = Declared {
                decorator: plain(target),
                name: FixtureName::Function,
                autouse: Autouse::Absent,
                options: Extent::Whole,
            };
            let keywords = call.map(|call| call.arguments.keywords.iter());
            for keyword in keywords.into_iter().flatten() {
                match keyword.arg.as_ref().map(|arg| arg.id.as_str()) {
                    None => declared.options = Extent::Partial,
                    Some("name") => {
                        declared.name = match shape(&keyword.value) {
                            Shape::Text(text) => FixtureName::Given(text.value.to_str().to_owned()),
                            Shape::Name(_)
                            | Shape::Attribute(_)
                            | Shape::Item(_)
                            | Shape::Call(_)
                            | Shape::Several(_)
                            | Shape::Set(_)
                            | Shape::Starred(_)
                            | Shape::Joined(_)
                            | Shape::Other => FixtureName::Computed,
                        };
                    }
                    Some("autouse") => {
                        declared.autouse = if let Expr::BooleanLiteral(given) = &keyword.value {
                            if given.value {
                                Autouse::True
                            } else {
                                Autouse::False
                            }
                        } else {
                            Autouse::Computed
                        };
                    }
                    Some(_) => {}
                }
            }
            declared
        })
    })
}

impl<'a> Walk<'a> {
    /// Returns the index of `body` among the enclosures, keeping it and
    /// each enclosure around it that nothing stood in before.
    fn opened(&mut self, body: &Within) -> Option<u32> {
        self.within.push((body.clone(), None));
        let index = self.stands();
        self.within.pop();
        index
    }

    /// Reads what a `def` writes before its body, in the order written:
    /// its decorators, its type parameters, each parameter with its
    /// annotation and its default, and what it returns; keeps it as a
    /// fixture where it is one, and each named parameter as a request where
    /// the `def` is kept so. Returns the index of `body` among the
    /// enclosures, where something of these stands in it.
    pub(super) fn signature(
        &mut self,
        function: &'a StmtFunctionDef,
        body: &Within,
    ) -> Option<u32> {
        for decorator in &function.decorator_list {
            self.every(&decorator.expression);
        }
        self.every_type_parameter(function.type_params.as_deref());
        let declared = declared(&function.decorator_list, &self.fixtures);
        let keeps = declared.is_some() || self.functions == 0;
        let mut opened = None;
        if let Some(declared) = declared {
            let within = self.stands();
            opened = self.opened(body);
            if let Some(index) = opened {
                self.found.fixtures.push(Fixture {
                    function: function.name.id.to_string(),
                    decorator: declared.decorator,
                    name: declared.name,
                    autouse: declared.autouse,
                    options: declared.options,
                    body: index,
                    place: self.lines.place(function.name.range.start().to_usize()),
                    within,
                });
            }
        }
        for parameter in function.parameters.iter_source_order() {
            if keeps
                && let AnyParameterRef::NonVariadic(named) = parameter
                && !named.parameter.name.id.is_empty()
            {
                if opened.is_none() {
                    opened = self.opened(body);
                }
                let name = &named.parameter.name;
                self.found.requests.push(Request {
                    requested: Requested::Parameter {
                        name: name.id.to_string(),
                        defaulted: named.default.is_some(),
                    },
                    place: self.lines.place(name.range.start().to_usize()),
                    within: opened,
                });
            }
            self.every_if(parameter.annotation());
            self.every_if(parameter.default());
        }
        self.every_if(function.returns.as_deref());
        opened
    }

    /// Keeps `call` as a request where its called name is `usefixtures` or
    /// `getfixturevalue`.
    pub(super) fn requested_by(&mut self, call: &ExprCall) {
        let Some(called) = called_name(&call.func) else {
            return;
        };
        let requested = match called {
            "usefixtures" => {
                let mut names = Vec::new();
                let mut extent = if call.arguments.keywords.is_empty() {
                    Extent::Whole
                } else {
                    Extent::Partial
                };
                for argument in &call.arguments.args {
                    if let Expr::StringLiteral(text) = argument {
                        names.push(text.value.to_str().to_owned());
                    } else {
                        extent = Extent::Partial;
                    }
                }
                Requested::UseFixtures {
                    called: plain(&call.func),
                    names,
                    extent,
                }
            }
            "getfixturevalue" => {
                let value = if let Some(Expr::StringLiteral(text)) = call.arguments.args.first() {
                    FixtureValue::Named(text.value.to_str().to_owned())
                } else {
                    FixtureValue::Computed
                };
                Requested::Value {
                    called: plain(&call.func),
                    value,
                }
            }
            _ => return,
        };
        let within = self.stands();
        self.found.requests.push(Request {
            requested,
            place: self.lines.place(call.range_start.to_usize()),
            within,
        });
    }
}
