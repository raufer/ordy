// SPDX-License-Identifier: MIT OR Apache-2.0
//! What pytest reads of a file, as written: the fixtures that it defines and
//! the fixtures that its functions and calls request. Which of them pytest
//! uses, by where the file stands, is read later.

use serde::{Deserialize, Serialize};

use super::names::Extent;
use super::place::Place;

/// Holds one fixture: a `def` or an `async def`, at any depth, whose first
/// decorator that is called `fixture` makes it one. A decorator is called
/// `fixture` when it is, or calls, a name or an attribute of that name:
/// `fixture`, `pytest.fixture` and `pytest.fixture(...)` are, whatever the
/// name refers to; or a name that an import of the file binds to pytest's
/// `fixture`, as `fx` after `from pytest import fixture as fx`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fixture {
    /// The function's name, as written.
    pub function: String,
    /// The decorator, as written, where it is a chain of names,
    /// `pytest.fixture`: the called chain of a call. None where the chain
    /// stands on something else, as `make().fixture` does.
    pub decorator: Option<String>,
    /// The name that a test requests the fixture by.
    pub name: FixtureName,
    /// Whether the fixture runs for every test that can see it, unasked.
    pub autouse: Autouse,
    /// Whether the decorator's options are every option that it is given:
    /// [`Extent::Partial`] where a `**` argument may give `name` or
    /// `autouse` too.
    pub options: Extent,
    /// The function's body, by its index among the facts' enclosures, which
    /// hold it for every fixture.
    pub body: u32,
    /// Where the function's name is written, after `def`.
    pub place: Place,
    /// The innermost body or guard that the `def` stands in, by its index
    /// among the facts' enclosures; none at the top level of its module.
    pub within: Option<u32>,
}

/// Names what a fixture's decorator gives as its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FixtureName {
    /// No `name=`: the fixture is requested by its function's name.
    Function,
    /// `name="..."`, a string literal: the fixture is requested by it.
    Given(String),
    /// `name=` with anything else: the text does not say.
    Computed,
}

/// Names what a fixture's decorator gives as `autouse=`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Autouse {
    /// No `autouse=`.
    Absent,
    /// `autouse=False`.
    False,
    /// `autouse=True`.
    True,
    /// `autouse=` with anything else: the text does not say.
    Computed,
}

/// Holds one request of a fixture, as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    /// What is requested, and how.
    pub requested: Requested,
    /// Where the request is written: a parameter's name, or the call.
    pub place: Place,
    /// The innermost body or guard that the request stands in, by its index
    /// among the facts' enclosures: for a parameter, the body of its own
    /// function, which the facts then hold; none at the top level of its
    /// module.
    pub within: Option<u32>,
}

/// Names how a fixture is requested.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Requested {
    /// A named parameter of a `def` that pytest could collect or call: one
    /// whose enclosing bodies are classes alone, under any guards, and any
    /// fixture. A parameter is positional only, positional or keyword only;
    /// `*args` and `**kwargs` request nothing, and neither does a `lambda`.
    /// A function inside a function is no test and no fixture, so its
    /// parameters are not kept.
    Parameter {
        /// The parameter's name.
        name: String,
        /// Whether the parameter has a default value, which pytest does not
        /// request.
        defaulted: bool,
    },
    /// A call whose called name is `usefixtures`, or ends in it, with the
    /// string literals of its positional arguments.
    UseFixtures {
        /// The called chain, as written: `pytest.mark.usefixtures`; none
        /// where it stands on something other than a chain of names.
        called: Option<String>,
        /// The string literals among its positional arguments, in order.
        names: Vec<String>,
        /// Whether they are every argument that it gives:
        /// [`Extent::Partial`] where another argument is no string literal.
        extent: Extent,
    },
    /// A call whose called name is `getfixturevalue`, or ends in it.
    Value {
        /// The called chain, as written: `request.getfixturevalue`; none
        /// where it stands on something other than a chain of names.
        called: Option<String>,
        /// The fixture that it asks for.
        value: FixtureValue,
    },
}

/// Names the fixture that a call of `getfixturevalue` asks for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FixtureValue {
    /// Its first argument is a string literal: that fixture.
    Named(String),
    /// Its first argument is anything else, or it has none: any fixture.
    Computed,
}
