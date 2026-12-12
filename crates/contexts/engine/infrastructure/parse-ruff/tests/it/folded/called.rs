// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that import, list or run modules by their names: each kept at
//! its place, by what is called as written, with the value of its argument
//! that names the modules, as the file's own text sets it. Each callee and
//! the argument read are those of `CPython` 3.15's `importlib`, `pkgutil`
//! and `builtins`, of `unittest.mock` and of pytest.

use facts::{Anchor, Call, Callee, Facts, Values};

use crate::given::read;

/// Returns any string, the value of an argument that is not worked out.
fn any() -> Values {
    Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    }
}

/// Returns the known strings `strings`.
fn known(strings: &[&str]) -> Values {
    Values::Known(strings.iter().map(|text| (*text).to_owned()).collect())
}

/// Returns each call of `facts` as its callee, what is called, its anchor
/// and its value, in the order of where they start.
fn calls(facts: &Facts) -> Vec<(Callee, Option<&str>, Option<Anchor>, &Values)> {
    facts
        .calls
        .iter()
        .map(|call: &Call| (call.callee, call.called.as_deref(), call.start, &call.value))
        .collect()
}

/// Each callee is kept by its name alone or written after its module's last name, with the argument that names its modules, by place or by keyword; a method of the same name on anything else is not kept.
///
/// Scenario: a file imports `importlib`, `pkgutil`, `pytest` and `unittest.mock`'s `mock`, then calls `importlib.import_module("pkg.plugins")`, `import_module(name="helpers")`, `__import__("pkg.a")`, `importlib.__import__("pkg.f")`, `pytest.importorskip("numpy")`, `importlib.util.find_spec("pkg.b")`, `pkgutil.resolve_name("pkg.c:attr")`, `mock.patch("pkg.d.thing")` and `mocker.patch(target="pkg.e.thing")`; then `client.patch("/users")`, `finder.find_spec(name)`, `self.import_module(name)` and `service.tasks().patch(body=task)`.
///
/// Expected behavior:
/// - the first nine are kept, each with its callee, what is called as written and its one known string, `helpers` of one part among them;
/// - the last four are not kept.
#[test]
fn each_callee_is_kept_by_its_name_and_a_method_of_another_object_is_not() {
    let source = "import importlib\nimport pkgutil\nimport pytest\nfrom unittest import mock\nimportlib.import_module(\"pkg.plugins\")\nimport_module(name=\"helpers\")\n__import__(\"pkg.a\")\nimportlib.__import__(\"pkg.f\")\npytest.importorskip(\"numpy\")\nimportlib.util.find_spec(\"pkg.b\")\npkgutil.resolve_name(\"pkg.c:attr\")\nmock.patch(\"pkg.d.thing\")\nmocker.patch(target=\"pkg.e.thing\")\nclient.patch(\"/users\")\nfinder.find_spec(name)\nself.import_module(name)\nservice.tasks().patch(body=task)\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [
            (
                Callee::ImportModule,
                Some("importlib.import_module"),
                None,
                &known(&["pkg.plugins"])
            ),
            (
                Callee::ImportModule,
                Some("import_module"),
                None,
                &known(&["helpers"])
            ),
            (Callee::Import, Some("__import__"), None, &known(&["pkg.a"])),
            (
                Callee::Import,
                Some("importlib.__import__"),
                None,
                &known(&["pkg.f"])
            ),
            (
                Callee::ImportOrSkip,
                Some("pytest.importorskip"),
                None,
                &known(&["numpy"])
            ),
            (
                Callee::FindSpec,
                Some("importlib.util.find_spec"),
                None,
                &known(&["pkg.b"])
            ),
            (
                Callee::ResolveName,
                Some("pkgutil.resolve_name"),
                None,
                &known(&["pkg.c:attr"])
            ),
            (
                Callee::Patch,
                Some("mock.patch"),
                None,
                &known(&["pkg.d.thing"])
            ),
            (
                Callee::Patch,
                Some("mocker.patch"),
                None,
                &known(&["pkg.e.thing"])
            ),
        ]
    );
}

/// An argument's value is folded as a computed string is, whatever it is: a name's value, an anchor, an open value, any string where the text does not work it out or the argument is not given, and no string where it is none.
///
/// Scenario: a file binds `NAME = "pkg.one"`, then calls `import_module(NAME)`; in a function, `import_module(f"{__name__}.{kind}")` and `import_module(kind)`, `kind` its parameter; `import_module()`; `import_module(None)`; and `import_module("pkg." + ("a" if flag else "b"))`.
///
/// Expected behavior:
/// - the first is the known string `pkg.one`;
/// - the second starts with the module's name and is any string after a dot;
/// - the third and the fourth are any string;
/// - the fifth is no string;
/// - the sixth is the known strings `pkg.a` and `pkg.b`, in order.
#[test]
fn an_argument_is_folded_whatever_it_is_and_any_string_where_it_is_not_worked_out() {
    let source = "from importlib import import_module\nNAME = \"pkg.one\"\nimport_module(NAME)\ndef load(kind):\n    import_module(f\"{__name__}.{kind}\")\n    import_module(kind)\nimport_module()\nimport_module(None)\nimport_module(\"pkg.\" + (\"a\" if flag else \"b\"))\n";

    let facts = read(source);

    let open = Values::Open {
        prefix: ".".to_owned(),
        suffix: String::new(),
    };
    let called = Some("import_module");
    assert_eq!(
        calls(&facts),
        [
            (Callee::ImportModule, called, None, &known(&["pkg.one"])),
            (Callee::ImportModule, called, Some(Anchor::Module), &open),
            (Callee::ImportModule, called, None, &any()),
            (Callee::ImportModule, called, None, &any()),
            (
                Callee::ImportModule,
                called,
                None,
                &Values::Known(Vec::new())
            ),
            (
                Callee::ImportModule,
                called,
                None,
                &known(&["pkg.a", "pkg.b"])
            ),
        ]
    );
}

/// A call that lists modules is read by its prefix where it is given one, and else, for `iter_modules`, by its path where that is a package's `__path__`, as the names that its caller goes on to load start; `walk_packages` given no prefix names the packages that it imports from the top, any string.
///
/// Scenario: a file imports `pkg.plugins as plugins` and `pkgutil`, then calls `pkgutil.walk_packages(plugins.__path__, plugins.__name__ + ".")`, `pkgutil.iter_modules(plugins.__path__)`, `pkgutil.iter_modules(__path__)`, `pkgutil.iter_modules([folder], prefix="")`, `pkgutil.walk_packages()`, `pkgutil.walk_packages(path, "pkg.tools.")`, `pkgutil.walk_packages(path=None)`, `pkgutil.iter_modules(None, "")`, `pkgutil.walk_packages(plugins.__path__)`, `pkgutil.walk_packages(plugins.__path__, "")` and `pkgutil.iter_modules(plugins.__path__, "")`.
///
/// Expected behavior:
/// - the first and the second start with the import of `pkg.plugins`, the first import, and are `.`;
/// - the third starts with the module's name and is `.`;
/// - the fourth and the fifth are any string;
/// - the sixth is the known string `pkg.tools.`;
/// - the seventh and the eighth are any string: a path of `None` is no path given, which lists every module on Python's path;
/// - the ninth and the tenth are any string, and the last starts with the import of `pkg.plugins` and is `.`.
#[test]
fn a_listing_call_is_read_by_its_prefix_and_else_by_a_package_s_path() {
    let source = "import pkg.plugins as plugins\nimport pkgutil\npkgutil.walk_packages(plugins.__path__, plugins.__name__ + \".\")\npkgutil.iter_modules(plugins.__path__)\npkgutil.iter_modules(__path__)\npkgutil.iter_modules([folder], prefix=\"\")\npkgutil.walk_packages()\npkgutil.walk_packages(path, \"pkg.tools.\")\npkgutil.walk_packages(path=None)\npkgutil.iter_modules(None, \"\")\npkgutil.walk_packages(plugins.__path__)\npkgutil.walk_packages(plugins.__path__, \"\")\npkgutil.iter_modules(plugins.__path__, \"\")\n";

    let facts = read(source);

    let walk = Some("pkgutil.walk_packages");
    let list = Some("pkgutil.iter_modules");
    let plugins = Some(Anchor::Imported(0));
    let dot = known(&["."]);
    assert_eq!(
        calls(&facts),
        [
            (Callee::WalkPackages, walk, plugins, &dot),
            (Callee::IterModules, list, plugins, &dot),
            (Callee::IterModules, list, Some(Anchor::Module), &dot),
            (Callee::IterModules, list, None, &any()),
            (Callee::WalkPackages, walk, None, &any()),
            (Callee::WalkPackages, walk, None, &known(&["pkg.tools."])),
            (Callee::WalkPackages, walk, None, &any()),
            (Callee::IterModules, list, None, &any()),
            (Callee::WalkPackages, walk, None, &any()),
            (Callee::WalkPackages, walk, None, &any()),
            (Callee::IterModules, list, plugins, &dot),
        ]
    );
}

/// A function called by its name alone is the library's where the file binds the name by an import, from whatever module, as from one that re-exports it, or where nothing binds it, as a builtin's name is.
///
/// Scenario: a file writes `from pkgutil import resolve_name`, `from mylib import import_module`, `from .helpers import find_spec`, and a `try` of `from unittest.mock import patch` whose `except ImportError:` defines `patch` itself, then calls `resolve_name("pkg.a:b")`, `import_module("pkg.c")`, `find_spec("pkg.f")`, `patch("pkg.d.e")`, `__import__("pkg.g")` and `importorskip("numpy")`; and in a function that binds `from helpers.listing import iter_modules`, calls `iter_modules(path, "pkg.i.")`.
///
/// Expected behavior:
/// - each of the seven calls is kept, with its one known string: the module that the name is imported from is not read.
#[test]
fn a_function_that_the_file_imports_from_any_module_is_the_library_s() {
    let source = "from pkgutil import resolve_name\nfrom mylib import import_module\nfrom .helpers import find_spec\ntry:\n    from unittest.mock import patch\nexcept ImportError:\n    def patch(target):\n        pass\nresolve_name(\"pkg.a:b\")\nimport_module(\"pkg.c\")\nfind_spec(\"pkg.f\")\npatch(\"pkg.d.e\")\n__import__(\"pkg.g\")\nimportorskip(\"numpy\")\ndef listed(path):\n    from helpers.listing import iter_modules\n    iter_modules(path, \"pkg.i.\")\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [
            (
                Callee::ResolveName,
                Some("resolve_name"),
                None,
                &known(&["pkg.a:b"])
            ),
            (
                Callee::ImportModule,
                Some("import_module"),
                None,
                &known(&["pkg.c"])
            ),
            (
                Callee::FindSpec,
                Some("find_spec"),
                None,
                &known(&["pkg.f"])
            ),
            (Callee::Patch, Some("patch"), None, &known(&["pkg.d.e"])),
            (Callee::Import, Some("__import__"), None, &known(&["pkg.g"])),
            (
                Callee::ImportOrSkip,
                Some("importorskip"),
                None,
                &known(&["numpy"])
            ),
            (
                Callee::IterModules,
                Some("iter_modules"),
                None,
                &known(&["pkg.i."])
            ),
        ]
    );
}

/// A function called by its name alone that the file defines itself, by a `def`, a class, an assignment, a parameter or a loop, and binds by no import, is another function: it is not kept.
///
/// Scenario: a file writes `def patch(target): ...`, `class find_spec: ...` and `import_module = make()`, then calls `patch("pkg.d.e")`, `find_spec("pkg.f")`, `import_module("pkg.c")` and `__import__("pkg.g")`; in a function whose parameter is `walk_packages`, calls `walk_packages(path, "pkg.h.")`; in a loop over `loaders` as `resolve_name`, calls `resolve_name("pkg.a:b")`; and in a function that defines its own `importorskip`, beside the module's `from pytest import importorskip`, calls `importorskip("numpy")`.
///
/// Expected behavior:
/// - `__import__`, which nothing binds, is kept;
/// - the other five calls are not.
#[test]
fn a_function_that_the_file_defines_itself_is_another_function() {
    let source = "from pytest import importorskip\ndef patch(target):\n    pass\nclass find_spec:\n    pass\nimport_module = make()\npatch(\"pkg.d.e\")\nfind_spec(\"pkg.f\")\nimport_module(\"pkg.c\")\n__import__(\"pkg.g\")\ndef walk(walk_packages, path):\n    walk_packages(path, \"pkg.h.\")\nfor resolve_name in loaders:\n    resolve_name(\"pkg.a:b\")\ndef skipped():\n    def importorskip(name):\n        pass\n    importorskip(\"numpy\")\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [(Callee::Import, Some("__import__"), None, &known(&["pkg.g"]))]
    );
}

/// `patch.dict` and `patch.multiple` given a string are read as `resolve_name` reads its name, and pytest's `monkeypatch.setattr` given a string and a value as `import_module` reads the target but for its last part; each given what may be no string is not kept, and neither is `monkeypatch.setattr` given three arguments.
///
/// Scenario: a file writes `from unittest import mock` and `from unittest.mock import patch`, then calls `patch.dict("pkg.conf.SETTINGS", {})`, `mock.patch.multiple(target="pkg.conf", a=1)`, `module_mocker.patch("pkg.a.thing")`, `monkeypatch.setattr("pkg.b.thing", 1)`, `patch.dict(os.environ, {})`, `monkeypatch.setattr(module, "thing", 1)` and `monkeypatch.setattr(target, 1)`, `target` a name that nothing binds; another file is a test that calls `monkeypatch.setattr("pkg.c.thing", 1)` alone.
///
/// Expected behavior:
/// - the first four are kept, each with what is called as written: `patch.dict` and `patch.multiple` as `resolve_name` and `module_mocker.patch` as `patch`, each of its one known string, and `monkeypatch.setattr` as `import_module`, of `pkg.b`;
/// - the last three are not kept;
/// - in a file that names no other function that loads modules, `monkeypatch.setattr("pkg.c.thing", 1)` in a test is kept, as `import_module` of `pkg.c`.
#[test]
fn a_patch_of_a_mapping_or_of_names_and_monkeypatch_setattr_given_a_string_are_read() {
    let source = "from unittest import mock\nfrom unittest.mock import patch\npatch.dict(\"pkg.conf.SETTINGS\", {})\nmock.patch.multiple(target=\"pkg.conf\", a=1)\nmodule_mocker.patch(\"pkg.a.thing\")\nmonkeypatch.setattr(\"pkg.b.thing\", 1)\npatch.dict(os.environ, {})\nmonkeypatch.setattr(module, \"thing\", 1)\nmonkeypatch.setattr(target, 1)\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [
            (
                Callee::ResolveName,
                Some("patch.dict"),
                None,
                &known(&["pkg.conf.SETTINGS"])
            ),
            (
                Callee::ResolveName,
                Some("mock.patch.multiple"),
                None,
                &known(&["pkg.conf"])
            ),
            (
                Callee::Patch,
                Some("module_mocker.patch"),
                None,
                &known(&["pkg.a.thing"])
            ),
            (
                Callee::ImportModule,
                Some("monkeypatch.setattr"),
                None,
                &known(&["pkg.b"])
            ),
        ]
    );
    let alone = read("def test(monkeypatch):\n    monkeypatch.setattr(\"pkg.c.thing\", 1)\n");
    assert_eq!(
        calls(&alone),
        [(
            Callee::ImportModule,
            Some("monkeypatch.setattr"),
            None,
            &known(&["pkg.c"])
        )]
    );
}

/// pytest's `monkeypatch.setattr` imports its target but for its last part, cut at the last dot, by the import system, part by part: it reads no `:`, as `patch` does, and refuses a target with no dot.
///
/// Scenario: a test calls `monkeypatch.setattr` given `"pkg.mod:Thing.attribute"`, `"pkg.my-mod.attribute"`, `"single"`, `f"{__name__}.attribute"`, `f"{__name__}{name}"` over the loop `for name in ("x", "y.z")`, and `f"pkg.{kind}.attribute"`, `kind` a name that nothing binds, each with the value 1; then `mock.patch("pkg.mod:Thing.attribute")`.
///
/// Expected behavior:
/// - the first is kept as `import_module` of `pkg.mod:Thing`, the second of `pkg.my-mod`, and the third of no name;
/// - after the module's own name, the fourth is kept as the known empty string, and the fifth once for each item: as any string for `x`, which holds no dot, and as `y` for `y.z`;
/// - the sixth keeps its open value as it is, any string between `pkg.` and `.attribute`;
/// - `mock.patch` is kept as `patch` of its whole target.
#[test]
fn monkeypatch_setattr_imports_its_target_but_for_its_last_part_and_reads_no_colon() {
    let source = "def test(monkeypatch):\n    monkeypatch.setattr(\"pkg.mod:Thing.attribute\", 1)\n    monkeypatch.setattr(\"pkg.my-mod.attribute\", 1)\n    monkeypatch.setattr(\"single\", 1)\n    monkeypatch.setattr(f\"{__name__}.attribute\", 1)\n    for name in (\"x\", \"y.z\"):\n        monkeypatch.setattr(f\"{__name__}{name}\", 1)\n    monkeypatch.setattr(f\"pkg.{kind}.attribute\", 1)\n    mock.patch(\"pkg.mod:Thing.attribute\")\n";

    let facts = read(source);

    let setattr = |start, value| {
        (
            Callee::ImportModule,
            Some("monkeypatch.setattr"),
            start,
            value,
        )
    };
    let open = Values::Open {
        prefix: "pkg.".to_owned(),
        suffix: ".attribute".to_owned(),
    };
    assert_eq!(
        calls(&facts),
        [
            setattr(None, &known(&["pkg.mod:Thing"])),
            setattr(None, &known(&["pkg.my-mod"])),
            setattr(None, &known(&[])),
            setattr(Some(Anchor::Module), &known(&[""])),
            setattr(Some(Anchor::Module), &any()),
            setattr(Some(Anchor::Module), &known(&["y"])),
            setattr(None, &open),
            (
                Callee::Patch,
                Some("mock.patch"),
                None,
                &known(&["pkg.mod:Thing.attribute"])
            ),
        ]
    );
}

/// `__import__` given a list of names that may be other than empty imports them beneath its module: its value is the module's name followed by a dot and any string.
///
/// Scenario: a file calls `__import__("pkg.a", fromlist=["b"])`, `__import__("pkg.c", None, None, ["*"])`, `__import__("pkg.d", fromlist=[])` and `__import__(name, fromlist=["x"])`.
///
/// Expected behavior:
/// - the first is any string after `pkg.a.`, the second after `pkg.c.`;
/// - the third is the known string `pkg.d`, its list empty;
/// - the fourth is any string.
#[test]
fn import_given_a_list_of_names_imports_them_beneath_its_module() {
    let source = "__import__(\"pkg.a\", fromlist=[\"b\"])\n__import__(\"pkg.c\", None, None, [\"*\"])\n__import__(\"pkg.d\", fromlist=[])\n__import__(name, fromlist=[\"x\"])\n";

    let facts = read(source);

    let after = |prefix: &str| Values::Open {
        prefix: prefix.to_owned(),
        suffix: String::new(),
    };
    let values: Vec<&Values> = facts.calls.iter().map(|call| &call.value).collect();
    assert_eq!(
        values,
        [
            &after("pkg.a."),
            &after("pkg.c."),
            &known(&["pkg.d"]),
            &any()
        ]
    );
}

/// `__import__` given a literal level of 1 or more is kept as the relative name that a `from` statement writes for it, its dots first, a name not worked out as any string after them; at level 0 as written, after its anchor as a folded string is; and as any string where its level is not worked out, where its name follows an anchor at a level of 1 or more, or where, after no anchor, its name starts with a dot.
///
/// Scenario: a file calls `__import__("tools", globals(), locals(), [], 2)`, `__import__("", globals(), fromlist=["util"], level=1)`, `__import__("conf", globals(), level=3, fromlist=["a"])`, `__import__("conf", level=0)`, `__import__("conf", level=depth)`, `__import__(".conf")` and `__import__(name, globals(), level=2)`. Another file, which calls no `globals()` and so binds `__name__` and `__package__` as Python does, calls `__import__(__name__ + "x")`, `__import__(__name__ + "x", level=1)`, `__import__(__name__ + ".x")`, `__import__(__package__, fromlist=["b"])` and `__import__(__package__ + ".b")`.
///
/// Expected behavior:
/// - the first is the known string `..tools`, its list empty;
/// - the second is any string after `.`, the dots alone followed by no other dot;
/// - the third is any string after `...conf.`;
/// - the fourth is the known string `conf`;
/// - the fifth and the sixth are any string;
/// - the seventh is any string after `..`;
/// - of the other file, the first starts with the module's name and is the known string `x`; the second is any string; the third starts with the module's name and is the known string `.x`; the fourth starts with the package's name and is any string after `.`; and the fifth starts with the package's name and is the known string `.b`.
#[test]
fn import_at_a_level_is_kept_as_a_relative_name_and_any_string_where_its_level_is_not_worked_out() {
    let source = "__import__(\"tools\", globals(), locals(), [], 2)\n__import__(\"\", globals(), fromlist=[\"util\"], level=1)\n__import__(\"conf\", globals(), level=3, fromlist=[\"a\"])\n__import__(\"conf\", level=0)\n__import__(\"conf\", level=depth)\n__import__(\".conf\")\n__import__(name, globals(), level=2)\n";
    let anchored = "__import__(__name__ + \"x\")\n__import__(__name__ + \"x\", level=1)\n__import__(__name__ + \".x\")\n__import__(__package__, fromlist=[\"b\"])\n__import__(__package__ + \".b\")\n";

    let facts = read(source);
    let of_the_anchored = read(anchored);

    let after = |prefix: &str| Values::Open {
        prefix: prefix.to_owned(),
        suffix: String::new(),
    };
    let kept: Vec<(Option<Anchor>, &Values)> = facts
        .calls
        .iter()
        .map(|call| (call.start, &call.value))
        .collect();
    assert_eq!(
        kept,
        [
            (None, &known(&["..tools"])),
            (None, &after(".")),
            (None, &after("...conf.")),
            (None, &known(&["conf"])),
            (None, &any()),
            (None, &any()),
            (None, &after("..")),
        ]
    );
    let anchored: Vec<(Option<Anchor>, &Values)> = of_the_anchored
        .calls
        .iter()
        .map(|call| (call.start, &call.value))
        .collect();
    assert_eq!(
        anchored,
        [
            (Some(Anchor::Module), &known(&["x"])),
            (None, &any()),
            (Some(Anchor::Module), &known(&[".x"])),
            (Some(Anchor::Package), &after(".")),
            (Some(Anchor::Package), &known(&[".b"])),
        ]
    );
}

/// A call is kept at each place that it stands at, from what is called to its closing bracket, in its innermost enclosure, in the order of where the calls start.
///
/// Scenario: a file calls `import_module(` on line 2 with its argument on line 3 and its bracket on line 4; then, in a function, `import_module("pkg.a")` twice on one line, the second inside the first's other argument.
///
/// Expected behavior:
/// - the first call starts on line 2, column 1, ends on line 4 and stands at the top level;
/// - the two others start on line 6, at columns 5 and 40, end on line 6 and stand in the function's body, enclosure 0.
#[test]
fn a_call_is_kept_at_each_place_from_what_is_called_to_its_closing_bracket() {
    let source = "from importlib import import_module\nimport_module(\n    \"pkg.a\"\n)\ndef load():\n    import_module(\"pkg.a\", package=str(import_module(\"pkg.a\")))\n";

    let facts = read(source);

    let at: Vec<(u32, u32, u32, Option<u32>)> = facts
        .calls
        .iter()
        .map(|call| {
            (
                call.place.line.get(),
                call.place.column.get(),
                call.last.get(),
                call.within,
            )
        })
        .collect();
    assert_eq!(
        at,
        [(2, 1, 4, None), (6, 5, 6, Some(0)), (6, 40, 6, Some(0))]
    );
}
