// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph given as its codebase is written, by its projects: each file read in its own search order by the reference model, and a list of projects that cannot be read refused at its line.

use model::Model;

use crate::case::checked;
use crate::first::Held;

use super::given::pages;

/// A case whose graph is given by its projects: `a` and `b` each hold
/// `utils.py`, and `a` and `c` each hold a `main.py` that imports `utils`.
/// Its list of projects stands on lines 6 to 10, each project on a line of
/// its own.
const PROJECTS: &str = r#"# A graph given by its projects

```toml layer-1
[graphs.tree]
files = ["a/main.py", "a/utils.py", "b/utils.py", "c/main.py"]
projects = [
  { folder = "a", roots = ["a"] },
  { folder = "b", roots = ["b"] },
  { folder = "c", roots = ["c"] },
]
written = [
  { in = "a/main.py", import = "utils" },
  { in = "c/main.py", import = "utils" },
]

[[rules]]
id = "a-reaches-no-other-utils"
form = "forbid"
subject = ["a/main.py"]
grain = "files"
to = ["b/utils.py"]

[[rules]]
id = "c-reaches-no-utils"
form = "forbid"
subject = ["c/main.py"]
grain = "files"
to = ["a/utils.py", "b/utils.py"]

[[judged]]
rule = "a-reaches-no-other-utils"
on = "tree"
verdict = "kept"
breaches = []

[[judged]]
rule = "c-reaches-no-utils"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "c/main.py", reached = "a/utils.py", chain = ["c/main.py", "a/utils.py"], certainty = "possible" },
  { member = "c/main.py", reached = "b/utils.py", chain = ["c/main.py", "b/utils.py"], certainty = "possible" },
]

[[selected]]
on = "tree"
selector = { imports = ["a/main.py"] }
files = ["a/utils.py"]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "a/main.py" = "import utils\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// The case `PROJECTS` with `from` replaced by `to`, once.
fn changed(from: &str, to: &str) -> String {
    assert!(PROJECTS.contains(from), "the case holds {from:?}");
    PROJECTS.replacen(from, to, 1)
}

/// A graph given by its projects is read in each file's own search order: a module that two projects hold is its own project's for a file of either, and each is possible for a file of a third.
///
/// Scenario: a case gives its graph as four files of three projects, each rooted at its own folder: `a` and `b` each hold `utils.py`, and `a/main.py` and `c/main.py` each import `utils`. It judges a forbid of `a/main.py` to the other project's `utils.py`, and a forbid of `c/main.py` to both, and asks the imports of `a/main.py`.
///
/// Expected behavior:
/// - the case holds, having compared two judgments and one set: the first forbid is kept, since `a/main.py` names its own project's module alone; the second is possibly broken, by a possible breach to each module; and `a/main.py` names `a/utils.py`.
#[test]
fn a_graph_given_by_its_projects_is_read_in_each_file_s_search_order() {
    let checked = checked("projects.md", PROJECTS, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 2,
            selected: 1
        })
    );
}

/// A list of projects that cannot be read, and one given beside `roots`, are each refused at their line.
///
/// Scenario: the members are four changes of the case, one at a time: `roots` given beside `projects`, on a line of its own before it; the first project given a key `src`; the second given no root; and the third given no `folder`.
///
/// Expected behavior:
/// - `roots` beside `projects` fails at the line of `roots`, 6, as a graph that gives both;
/// - the stray key fails at its project's line, 7, as no key of the table;
/// - the project with no root fails at its line, 8, as giving none;
/// - the project with no folder fails at its line, 9, as lacking the key.
#[test]
fn projects_that_cannot_be_read_or_that_stand_beside_roots_are_refused_at_their_line() {
    let members = [
        (
            "projects = [",
            "roots = [\".\"]\nprojects = [",
            "projects.md:6: A graph that is read from its statements gives `written` with `roots` or with `projects`, one of the two, and `binds`, `external` and `missing` with them alone.",
        ),
        (
            "{ folder = \"a\", roots = [\"a\"] }",
            "{ folder = \"a\", roots = [\"a\"], src = true }",
            "projects.md:7: `src` is no key of this table.",
        ),
        (
            "{ folder = \"b\", roots = [\"b\"] }",
            "{ folder = \"b\", roots = [] }",
            "projects.md:8: A project gives one root at least, and `roots` holds none.",
        ),
        (
            "{ folder = \"c\", roots = [\"c\"] }",
            "{ roots = [\"c\"] }",
            "projects.md:9: The table lacks the key `folder`.",
        ),
    ];

    let failures = members.map(|(from, to, _)| {
        checked("projects.md", &changed(from, to), &Model, &pages()).map(|(held, _)| held)
    });

    for ((_, to, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![(*expected).to_owned()]), "{to}");
    }
}
