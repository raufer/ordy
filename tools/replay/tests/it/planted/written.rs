// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph given as its codebase is written: its roots and its statements read into edges by the reference model, the external packages and the missing imports that it states held to what the statements keep, each statement that cannot be read refused at its line, and a name that a file binds read as a possible edge.

use model::Model;

use crate::case::checked;
use crate::first::Held;

use super::given::{pages, planted};

/// A case whose graph is given as written: `app.py` imports `pkg.core` and,
/// later, `requests`, which the codebase does not hold, and `pkg/core.py`
/// imports `pkg.gone`, which the package does not hold. Its statements
/// stand on lines 8 to 10, and what they keep on lines 12 and 13.
const WRITTEN: &str = r#"# A graph given as its codebase is written

```toml layer-1
[graphs.tree]
files = ["app.py", "pkg/__init__.py", "pkg/core.py"]
roots = ["."]
written = [
  { in = "app.py", import = "pkg.core" },
  { in = "app.py", import = "requests", stands = "later" },
  { in = "pkg/core.py", import = "pkg.gone" },
]
external = [["app.py", "requests", "later"]]
missing = [["pkg/core.py", "pkg.gone", "at import"]]

[[rules]]
id = "app-reaches-no-package-file"
form = "forbid"
subject = ["app.py"]
grain = "files"
to = ["pkg/__init__.py"]

[[judged]]
rule = "app-reaches-no-package-file"
on = "tree"
verdict = "broken"
breaches = [
  { member = "app.py", reached = "pkg/__init__.py", chain = ["app.py", "pkg/__init__.py"], certainty = "certain" },
]

[[selected]]
on = "tree"
selector = { imports = ["pkg/core.py"] }
files = ["pkg/__init__.py"]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "app.py" = "import pkg.core\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// The case `WRITTEN` with `from` replaced by `to`, once.
fn written(from: &str, to: &str) -> String {
    assert!(WRITTEN.contains(from), "the case holds {from:?}");
    WRITTEN.replacen(from, to, 1)
}

/// A graph given as written is read into its edges, to the file that each statement names and to each package on the way, and a missing import names the last file that its name gives.
///
/// Scenario: a case gives its graph as three files under the top and three statements: `app.py` imports `pkg.core` and, later, `requests`, and `pkg/core.py` imports `pkg.gone`. It states the one external package and the one missing import, judges a forbid of `app.py` to `pkg/__init__.py`, and asks the imports of `pkg/core.py`; it is checked on the model.
///
/// Expected behavior:
/// - the case holds, having compared one judgment and one set: the forbid is broken by the one hop to the package's file, loaded on the way to `pkg.core`, and `pkg/core.py` names the package's file by its missing import.
#[test]
fn a_graph_given_as_written_is_read_into_its_edges_in_a_case() {
    let checked = checked("written.md", WRITTEN, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 1,
            selected: 1
        })
    );
}

/// A statement of a graph that cannot be read, or that Python could not write, is refused at its line.
///
/// Scenario: the members are ten changes of the case, one at a time: its first statement put in `main.py`, no file of the graph; that statement given `from` beside `import`; its second statement said to stand `soon`; and its third written from `pkg..core`, as `import pkg..core`, as `import my-mod`, as `import class.x`, as importing the name `core.x`, as importing no name, and as importing the name `*`.
///
/// Expected behavior:
/// - the statement in `main.py`, and the one with `from` beside `import`, each fail at line 8;
/// - `soon` fails at line 9 as no hop word;
/// - each of the seven others fails at line 10: the four names with a part that is empty, no identifier or a keyword as no dotted name, the two names imported as no name that a statement imports, and the empty list as importing no name.
#[test]
fn a_statement_that_cannot_be_read_or_that_python_cannot_write_is_refused_at_its_line() {
    let first = "{ in = \"app.py\", import = \"pkg.core\" }";
    let third = "import = \"pkg.gone\"";
    let no_name = |name: &str| {
        format!(
            "written.md:10: `{name}` is no name that a statement imports: it is no identifier, or is a keyword."
        )
    };
    let members = [
        (first, "{ in = \"main.py\", import = \"pkg.core\" }", "written.md:8: `main.py` is no file of the graph, so it holds no statement.".to_owned()),
        (first, "{ in = \"app.py\", import = \"pkg.core\", from = \"pkg\" }", "written.md:8: A statement is `import`, a dotted name; or `from` with `names`; or `from` with `star = true`.".to_owned()),
        ("stands = \"later\"", "stands = \"soon\"", "written.md:9: `soon` is none of `at import`, `later`, `for types only`.".to_owned()),
        (third, "from = \"pkg..core\", names = [\"x\"]", "written.md:10: `pkg..core` is no dotted name, and no dots with a dotted name or none after them.".to_owned()),
        (third, "import = \"pkg..core\"", "written.md:10: `pkg..core` is no dotted name.".to_owned()),
        (third, "import = \"my-mod\"", "written.md:10: `my-mod` is no dotted name.".to_owned()),
        (third, "import = \"class.x\"", "written.md:10: `class.x` is no dotted name.".to_owned()),
        (third, "from = \"pkg\", names = [\"core.x\"]", no_name("core.x")),
        (third, "from = \"pkg\", names = []", "written.md:10: A `from` imports one name at least, and `names` holds none.".to_owned()),
        (third, "from = \"pkg\", names = [\"*\"]", no_name("*")),
    ];

    let failures = members.each_ref().map(|(from, to, _)| {
        checked("written.md", &written(from, to), &Model, &pages()).map(|_| ())
    });

    for ((_, to, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![expected.clone()]), "{to}");
    }
}

/// A graph whose statements keep other external packages or missing imports than it states, or that gives `roots`, `binds` or `external` without what they go with, is refused at its line.
///
/// Scenario: the members are four changes of the case, one at a time: its `roots` left out; its `external` left empty; its `external` given one package more than the statements name; and its `missing` given the hop word `later`. Then the planted case, whose graph gives its edges, is given `external = []`, and then `binds = []`, after them.
///
/// Expected behavior:
/// - with no `roots`, the case fails at the statements' line, then 6, as a graph that gives one without the other;
/// - the empty `external`, the one with a package more, and the `missing` that stands otherwise, each fail at the statements' line, 7, naming what the statements keep and what the graph states;
/// - the planted case fails at the line of the stray key, 7, for `external` and for `binds`.
#[test]
fn a_graph_that_keeps_otherwise_than_it_states_or_gives_a_stray_key_is_refused_at_its_line() {
    let alone = "A graph that is read from its statements gives `roots` and `written`, each with the other, and `binds`, `external` and `missing` with them alone.";
    let external = "external = [[\"app.py\", \"requests\", \"later\"]]";
    let kept = "(\"app.py\", \"requests\", Later)";
    let members = [
        ("roots = [\".\"]\n", "", format!("written.md:6: {alone}")),
        (external, "external = []", format!("written.md:7: The statements keep the external packages {{{kept}}}, and the graph states {{}}.")),
        (external, "external = [[\"app.py\", \"requests\", \"later\"], [\"app.py\", \"zz\", \"later\"]]", format!("written.md:7: The statements keep the external packages {{{kept}}}, and the graph states {{{kept}, (\"app.py\", \"zz\", Later)}}.")),
        ("\"pkg.gone\", \"at import\"", "\"pkg.gone\", \"later\"", "written.md:7: The statements keep the missing imports {(\"pkg/core.py\", \"pkg.gone\", AtImport)}, and the graph states {(\"pkg/core.py\", \"pkg.gone\", Later)}.".to_owned()),
    ];
    let edges = "certain = [[\"a.py\", \"b.py\"], [\"b.py\", \"c.py\"]]";

    let failures = members.each_ref().map(|(from, to, _)| {
        checked("written.md", &written(from, to), &Model, &pages()).map(|_| ())
    });
    let stray = ["external", "binds"].map(|key| {
        let given = planted(edges, &format!("{edges}\n{key} = []"));
        checked("planted.md", &given, &Model, &pages()).map(|_| ())
    });

    for ((_, to, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![expected.clone()]), "{to}");
    }
    let refused = Err(vec![format!("planted.md:7: {alone}")]);
    assert_eq!(stray, [refused.clone(), refused]);
}

/// A case whose statement imports from a package a name that the package's
/// file binds at its top level, beside a module of that name.
const BOUND: &str = r#"# A name that a package's file binds

```toml layer-1
[graphs.tree]
files = ["p/__init__.py", "p/n.py", "q.py"]
roots = ["."]
written = [
  { in = "q.py", from = "p", names = ["n"] },
]
binds = [["p/__init__.py", "n"]]

[[rules]]
id = "q-loads-no-n"
form = "forbid"
subject = ["q.py"]
grain = "files"
to = ["p/n.py"]

[[judged]]
rule = "q-loads-no-n"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "q.py", reached = "p/n.py", chain = ["q.py", "p/n.py"], certainty = "possible" },
]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "q.py" = "from p import n\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 0
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// The edge of `from p import n` to the module `p.n` is possible where the case states that the package's file binds `n`, and certain where it states none.
///
/// Scenario: a case gives the package `p`, its module `n` and `q.py`, which holds `from p import n`, states that `p/__init__.py` binds `n`, and judges a forbid of `q.py` to `p/n.py` as possibly broken, by one possible breach; it is checked on the model, and again with its `binds` left out.
///
/// Expected behavior:
/// - the case holds, having compared one judgment;
/// - with no name bound the case fails: the edge is then certain, and the forbid broken.
#[test]
fn a_name_that_a_package_s_file_binds_makes_the_edge_to_its_module_possible_in_a_case() {
    let unbound = BOUND.replacen("binds = [[\"p/__init__.py\", \"n\"]]\n", "", 1);

    let held = checked("bound.md", BOUND, &Model, &pages()).map(|(held, _)| held);
    let certain = checked("bound.md", &unbound, &Model, &pages()).map(|_| ());

    assert_eq!(
        held,
        Ok(Held {
            judged: 1,
            selected: 0
        })
    );
    assert!(certain.is_err() && unbound != BOUND, "{certain:?}");
}
