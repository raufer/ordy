// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph given as its codebase is written: its roots and its statements read into edges by the reference model, the external packages and the missing imports that it states held to what the statements keep, and each statement that cannot be read refused at its line.

use model::Model;

use crate::case::checked;
use crate::first::Held;

use super::given::pages;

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

/// A graph's statements that cannot be read, or that keep other external packages or missing imports than the graph states, are each refused at their line.
///
/// Scenario: the members are seven changes of the case, one at a time: its `roots` left out; its first statement put in `main.py`, no file of the graph; that statement given `from` beside `import`; its second statement said to stand `soon`; its third written from `pkg..core`; its `external` left empty; and its `missing` given the hop word `later`.
///
/// Expected behavior:
/// - with no `roots`, it fails at the statements' line, then 6, as a graph that gives one without the other;
/// - the statement in `main.py`, and the one with `from` beside `import`, each fail at line 8;
/// - `soon` fails at line 9 as no hop word, and `pkg..core` at line 10 as no dotted name;
/// - the empty `external`, and the `missing` that stands otherwise, each fail at the statements' line, 7, naming what the statements keep and what the graph states.
#[test]
fn a_graph_s_statements_that_cannot_be_read_or_keep_otherwise_are_refused_at_their_line() {
    let first = "{ in = \"app.py\", import = \"pkg.core\" }";
    let members = [
        (
            "roots = [\".\"]\n",
            "",
            "written.md:6: A graph that is read from its statements gives `roots` and `written`, each with the other, and `external` and `missing` with them alone.",
        ),
        (
            first,
            "{ in = \"main.py\", import = \"pkg.core\" }",
            "written.md:8: `main.py` is no file of the graph, so it holds no statement.",
        ),
        (
            first,
            "{ in = \"app.py\", import = \"pkg.core\", from = \"pkg\" }",
            "written.md:8: A statement is `import`, a dotted name; or `from` with `names`; or `from` with `star = true`.",
        ),
        (
            "stands = \"later\"",
            "stands = \"soon\"",
            "written.md:9: `soon` is none of `at import`, `later`, `for types only`.",
        ),
        (
            "import = \"pkg.gone\"",
            "from = \"pkg..core\", names = [\"x\"]",
            "written.md:10: `pkg..core` is no dotted name, and no dots with a dotted name or none after them.",
        ),
        (
            "external = [[\"app.py\", \"requests\", \"later\"]]",
            "external = []",
            "written.md:7: The statements keep the external packages {(\"app.py\", \"requests\", Later)}, and the graph states {}.",
        ),
        (
            "\"pkg.gone\", \"at import\"",
            "\"pkg.gone\", \"later\"",
            "written.md:7: The statements keep the missing imports {(\"pkg/core.py\", \"pkg.gone\", AtImport)}, and the graph states {(\"pkg/core.py\", \"pkg.gone\", Later)}.",
        ),
    ];

    let failures = members.map(|(from, to, _)| {
        checked("written.md", &written(from, to), &Model, &pages()).map(|_| ())
    });

    for ((from, _, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![(*expected).to_owned()]), "{from}");
    }
}
