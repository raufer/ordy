// SPDX-License-Identifier: MIT OR Apache-2.0
//! pytest's fixtures and their requests, as the text writes them: each
//! fixture with its options, each parameter of a `def` that pytest could
//! collect or call, and each call of `usefixtures` and `getfixturevalue`.

use facts::{Autouse, Extent, Facts, FixtureName, FixtureValue, Place, Requested, Within};

use crate::given::{around, at, class, function, method, read};

/// A file of six fixtures and the parameters of five tests and helpers,
/// each `def` on a line that the tests below name.
const FIXTURES: &str = "import pytest\nfrom pytest import fixture\nfrom app import plugins\n\n\n@pytest.fixture\ndef plain(tmp_path, /, size=3, *args, flag, **kwargs):\n    pass\n\n\n@fixture(name=\"db\", autouse=True)\nasync def database():\n    pass\n\n\n@other\n@plugins.fixture(name=NAME, autouse=False, **options)\ndef computed(request):\n    pass\n\n\n@pytest.fixture(autouse=flag)\ndef unsure():\n    pass\n\n\n@pytest.mark.parametrize(\"x\", [1])\n@factory().fixture\ndef built():\n    pass\n\n\nclass TestGroup:\n    @pytest.fixture\n    def inner(self):\n        def helper(hidden):\n            pass\n\n    def test_one(self, inner):\n        pass\n\n\ndef test_two(plain, db=None):\n    def nested(lost):\n        pass\n";

/// One fixture as the test states it: its function, its decorator, its
/// name, its autouse and its options; where its function is named; what it
/// stands in, and what its body stands in, from the outside in.
type Stated = (
    String,
    Option<String>,
    FixtureName,
    Autouse,
    Extent,
    Place,
    Vec<Within>,
    Vec<Within>,
);

/// Returns each fixture of `facts`, as the test states one.
fn fixtures(facts: &Facts) -> Vec<Stated> {
    facts
        .fixtures
        .iter()
        .map(|each| {
            (
                each.function.clone(),
                each.decorator.clone(),
                each.name.clone(),
                each.autouse,
                each.options,
                each.place,
                around(facts, each.within),
                around(facts, Some(each.body)),
            )
        })
        .collect()
}

/// Returns each request of `facts`, with where it is written and what it
/// stands in.
fn requests(facts: &Facts) -> Vec<(Requested, Place, Vec<Within>)> {
    facts
        .requests
        .iter()
        .map(|each| {
            (
                each.requested.clone(),
                each.place,
                around(facts, each.within),
            )
        })
        .collect()
}

/// Returns the request of the parameter `name`, with no default.
fn parameter(name: &str) -> Requested {
    Requested::Parameter {
        name: name.to_owned(),
        defaulted: false,
    }
}

/// Returns the request of the parameter `name`, with a default.
fn defaulted(name: &str) -> Requested {
    Requested::Parameter {
        name: name.to_owned(),
        defaulted: true,
    }
}

/// Returns `text`, owned, where there is one.
fn text(text: Option<&str>) -> Option<String> {
    text.map(str::to_owned)
}

/// A fixture is a `def`, at any depth, among whose decorators one is called `fixture`, with the options of the first such one as written.
///
/// Scenario: the file `FIXTURES`: `@pytest.fixture` bare on `plain`; `@fixture(name="db", autouse=True)` on `async def database`; `@other` then `@plugins.fixture(name=NAME, autouse=False, **options)` on `computed`; `@pytest.fixture(autouse=flag)` on `unsure`; `@pytest.mark.parametrize` then `@factory().fixture` on `built`; and `@pytest.fixture` on the method `inner` of the class `TestGroup`. The tests `test_one` and `test_two` and the helpers nested in them are no fixtures.
///
/// Expected behavior:
/// - the fixtures are exactly the six, in the order written, each at its function's name;
/// - each decorator is kept as written where it is a plain chain, and none for `factory().fixture`;
/// - the names are the function's, `db` as given, and computed for `NAME`; the autouses absent, true, false, computed and absent; the options partial for the `**` alone;
/// - `inner` stands in the class, and each fixture's body is among the enclosures: a function's, or the method's in the class.
#[test]
fn a_fixture_is_a_def_among_whose_decorators_one_is_called_fixture() {
    let facts = read(FIXTURES);

    let found = fixtures(&facts);

    let whole = Extent::Whole;
    assert_eq!(
        found,
        [
            (
                "plain".to_owned(),
                text(Some("pytest.fixture")),
                FixtureName::Function,
                Autouse::Absent,
                whole,
                at(7, 5),
                vec![],
                vec![function("plain")],
            ),
            (
                "database".to_owned(),
                text(Some("fixture")),
                FixtureName::Given("db".to_owned()),
                Autouse::True,
                whole,
                at(12, 11),
                vec![],
                vec![function("database")],
            ),
            (
                "computed".to_owned(),
                text(Some("plugins.fixture")),
                FixtureName::Computed,
                Autouse::False,
                Extent::Partial,
                at(18, 5),
                vec![],
                vec![function("computed")],
            ),
            (
                "unsure".to_owned(),
                text(Some("pytest.fixture")),
                FixtureName::Function,
                Autouse::Computed,
                whole,
                at(23, 5),
                vec![],
                vec![function("unsure")],
            ),
            (
                "built".to_owned(),
                None,
                FixtureName::Function,
                Autouse::Absent,
                whole,
                at(29, 5),
                vec![],
                vec![function("built")],
            ),
            (
                "inner".to_owned(),
                text(Some("pytest.fixture")),
                FixtureName::Function,
                Autouse::Absent,
                whole,
                at(35, 9),
                vec![class("TestGroup")],
                vec![class("TestGroup"), method("inner")],
            ),
        ]
    );
}

/// A name that the file's own imports bind to pytest's `fixture` is called `fixture`, under its alias, wherever the import stands.
///
/// Scenario: a file that runs `from pytest import fixture as fx`, `import pytest as pt` and `from elsewhere import fixture as fz`; then `@fx` on `aliased`, `@pt.fixture(name="n")` on `through_module`, `@fz` on `not_pytest_s`, `@inner` on `bound_later`, and a function `f` whose body runs `from pytest import fixture as inner`, after the `def` that `@inner` decorates.
///
/// Expected behavior:
/// - the fixtures are exactly `aliased`, `through_module` and `bound_later`, each with its decorator as written;
/// - `through_module` is requested by `n`, the others by their function's name;
/// - `@fz` makes no fixture: `fixture` of another module is not pytest's.
#[test]
fn a_name_that_the_file_s_imports_bind_to_pytest_s_fixture_is_called_fixture() {
    let source = "from pytest import fixture as fx\nimport pytest as pt\nfrom elsewhere import fixture as fz\n@fx\ndef aliased():\n    pass\n@pt.fixture(name=\"n\")\ndef through_module():\n    pass\n@fz\ndef not_pytest_s():\n    pass\n@inner\ndef bound_later():\n    pass\ndef f():\n    from pytest import fixture as inner\n";

    let found = fixtures(&read(source));

    let fixture = |defined: &str, decorator: &str, name: FixtureName, line: u32| {
        (
            defined.to_owned(),
            text(Some(decorator)),
            name,
            Autouse::Absent,
            Extent::Whole,
            at(line, 5),
            vec![],
            vec![function(defined)],
        )
    };
    assert_eq!(
        found,
        [
            fixture("aliased", "fx", FixtureName::Function, 5),
            fixture(
                "through_module",
                "pt.fixture",
                FixtureName::Given("n".to_owned()),
                8
            ),
            fixture("bound_later", "inner", FixtureName::Function, 14),
        ]
    );
}

/// A named parameter is a request of a `def` that pytest could collect or call, standing in its body, and not of a function nested in a function.
///
/// Scenario: the file `FIXTURES`: the fixture `plain` has a positional-only `tmp_path`, `size=3`, `*args`, a keyword-only `flag` and `**kwargs`; the fixture `computed` has `request`; the method `inner` has `self` and holds `helper(hidden)`; the method `test_one` has `self` and `inner`; and the function `test_two` has `plain` and `db=None`, and holds `nested(lost)`.
///
/// Expected behavior:
/// - the requests are exactly `tmp_path`, `size`, `flag`, `request`, `self`, `self`, `inner`, `plain` and `db`, in the order written, each at its name;
/// - `size` and `db` have a default, and no other;
/// - each stands in its own function's or method's body;
/// - neither `*args` nor `**kwargs` is a request, nor `hidden` and `lost`, whose functions are nested in a function.
#[test]
fn a_named_parameter_is_a_request_of_a_def_that_pytest_could_collect_or_call() {
    let facts = read(FIXTURES);

    let found = requests(&facts);

    let plain = || vec![function("plain")];
    let group = |name| vec![class("TestGroup"), method(name)];
    let two = || vec![function("test_two")];
    assert_eq!(
        found,
        [
            (parameter("tmp_path"), at(7, 11), plain()),
            (defaulted("size"), at(7, 24), plain()),
            (parameter("flag"), at(7, 39), plain()),
            (parameter("request"), at(18, 14), vec![function("computed")]),
            (parameter("self"), at(35, 15), group("inner")),
            (parameter("self"), at(39, 18), group("test_one")),
            (parameter("inner"), at(39, 24), group("test_one")),
            (parameter("plain"), at(43, 14), two()),
            (defaulted("db"), at(43, 21), two()),
        ]
    );
}

/// A fixture nested in a function keeps its parameters, and a def whose only enclosing bodies are classes keeps them under any guard.
///
/// Scenario: a function `outer` holds a fixture `deep(a)` and a helper `plain(b)`; an `if` at the top holds `def guarded(c)`; and the class `K`, inside a class `J`, holds `def m(self)`.
///
/// Expected behavior:
/// - `deep` is a fixture standing in the body of `outer`;
/// - the requests are `a`, in the body of `deep`; `c`, in the body of `guarded` inside the `if`; and `self`, in the body of `m` inside both classes;
/// - `b` is no request.
#[test]
fn a_nested_fixture_keeps_its_parameters_and_a_guarded_def_keeps_its_own() {
    let source = "def outer():\n    @pytest.fixture\n    def deep(a):\n        pass\n    def plain(b):\n        pass\nif x:\n    def guarded(c):\n        pass\nclass J:\n    class K:\n        def m(self):\n            pass\n";

    let facts = read(source);

    let fixtures: Vec<_> = facts
        .fixtures
        .iter()
        .map(|each| (each.function.clone(), around(&facts, each.within)))
        .collect();
    assert_eq!(fixtures, [("deep".to_owned(), vec![function("outer")])]);
    assert_eq!(
        requests(&facts),
        [
            (
                parameter("a"),
                at(3, 14),
                vec![function("outer"), function("deep")]
            ),
            (
                parameter("c"),
                at(8, 17),
                vec![Within::Guard(facts::Guard::If), function("guarded")]
            ),
            (
                parameter("self"),
                at(12, 15),
                vec![class("J"), class("K"), method("m")]
            ),
        ]
    );
}

/// A call whose called name is `usefixtures` requests its string literals, and one whose called name is `getfixturevalue` its first, or any fixture where that is computed.
///
/// Scenario: `@pytest.mark.usefixtures("a", "b")` on a class; inside a test, `usefixtures("c", name)`, with a computed argument; `marks().usefixtures(*names)`, called on a call; `request.getfixturevalue("d")`; `request.getfixturevalue(other)`; and `getfixturevalue()`, with no argument.
///
/// Expected behavior:
/// - the requests are, in the order written, the decorator's `a` and `b` whole, standing where the class stands; `c` in part, as `name` is computed; no name, in part, called on no plain chain; `d`; and computed twice;
/// - each call is at its first character, and the called name is kept as written where it is a plain chain;
/// - the parameter of the test is a request beside them.
#[test]
fn a_call_of_usefixtures_or_getfixturevalue_is_a_request() {
    let source = "@pytest.mark.usefixtures(\"a\", \"b\")\nclass TestCalls:\n    pass\ndef test(request):\n    usefixtures(\"c\", name)\n    marks().usefixtures(*names)\n    request.getfixturevalue(\"d\")\n    request.getfixturevalue(other)\n    getfixturevalue()\n";

    let facts = read(source);

    let uses = |called: Option<&str>, names: &[&str], extent| Requested::UseFixtures {
        called: text(called),
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        extent,
    };
    let value = |called: Option<&str>, value| Requested::Value {
        called: text(called),
        value,
    };
    let test = || vec![function("test")];
    assert_eq!(
        requests(&facts),
        [
            (
                uses(Some("pytest.mark.usefixtures"), &["a", "b"], Extent::Whole),
                at(1, 2),
                vec![]
            ),
            (parameter("request"), at(4, 10), test()),
            (
                uses(Some("usefixtures"), &["c"], Extent::Partial),
                at(5, 5),
                test()
            ),
            (uses(None, &[], Extent::Partial), at(6, 5), test()),
            (
                value(
                    Some("request.getfixturevalue"),
                    FixtureValue::Named("d".to_owned())
                ),
                at(7, 5),
                test()
            ),
            (
                value(Some("request.getfixturevalue"), FixtureValue::Computed),
                at(8, 5),
                test()
            ),
            (
                value(Some("getfixturevalue"), FixtureValue::Computed),
                at(9, 5),
                test()
            ),
        ]
    );
}
