// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case's imports and importers, each given a point of its own or following its rule's, and refused mechanisms.

use model::Model;

use crate::case::checked;
use crate::first::Held;

use super::given::{pages, planted};

/// A case whose sets ask imports up to their own point and importers given
/// none, and whose bound counts imports given none, in a rule up to
/// `at-import`.
const NAMES: &str = r#"# Imports up to a point

```toml layer-1
[graphs.tree]
files = ["a.py", "b.py", "c.py"]
certain = [["a.py", "b.py", "later"], ["a.py", "c.py"]]

[[rules]]
id = "a-names-nothing-at-import"
form = "bound"
count = { imports = ["a.py"] }
at_most = 0
when = "at-import"

[[judged]]
rule = "a-names-nothing-at-import"
side = "upper"
on = "tree"
verdict = "broken"
breaches = [
  { count = 1, counted = ["c.py"], certainty = "certain" },
]

[[selected]]
on = "tree"
selector = { imports = ["a.py"], when = "at-import" }
files = ["c.py"]

[[selected]]
on = "tree"
selector = { importers = ["b.py"] }
files = ["a.py"]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "a.py" = "import c\n" }

[[commands]]
line = 'importa check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// Imports given a point of their own follow it, imports given none follow their rule's point, and importers asked outside a rule follow every edge.
///
/// Scenario: on a graph where `a.py` names `b.py` later and `c.py` at import, a case asks the imports of `a.py` up to `at-import`, the importers of `b.py` given no point, and judges a bound, up to `at-import`, of at most no file on the imports of `a.py` given no point; it is checked on the model.
///
/// Expected behavior:
/// - the case holds, having compared one judgment and two sets: the imports up to `at-import` are `c.py`, the importers of `b.py` are `a.py`, and the bound counts `c.py` alone.
#[test]
fn imports_follow_their_own_point_or_their_rule_s_in_a_case() {
    let checked = checked("names.md", NAMES, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 1,
            selected: 2
        })
    );
}

/// Imports given mechanisms are refused at their line, since a name is by an import statement alone.
///
/// Scenario: the planted case's set is given the imports of `a.py` with the mechanisms `import statement`.
///
/// Expected behavior:
/// - it fails once, at the set's selector's line, 25, as no key of its table.
#[test]
fn imports_given_mechanisms_are_refused_at_their_line() {
    let given = planted(
        "selector = { reach = [\"a.py\"] }",
        "selector = { imports = [\"a.py\"], mechanisms = [\"import statement\"] }",
    );

    let failures = checked("planted.md", &given, &Model, &pages()).map(|_| ());

    assert_eq!(
        failures,
        Err(vec![
            "planted.md:25: `mechanisms` is no key of this table.".to_owned()
        ])
    );
}
