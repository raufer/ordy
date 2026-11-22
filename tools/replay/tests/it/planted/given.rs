// SPDX-License-Identifier: MIT OR Apache-2.0
//! The planted case, which holds on the model, and three implementations of the pages that are wrong for it.

use model::{
    Breach, Files, Graph, Holds, Implementation, Judgment, Model, OnUnits, Rule, Selector, State,
    Unbound,
};

/// A case that holds on the model: `a.py` reaches `c.py` through `b.py`, so
/// that its forbid is broken by one breach, and the reach of `a.py` names the
/// three files. Its first layer's text starts on line 4, its judgment on
/// line 16, its breach on line 20, its expected set on line 26, and its
/// second layer's one command line on line 34.
pub(crate) const PLANTED: &str = r#"# A planted case

```toml layer-1
[graphs.tree]
files = ["a.py", "b.py", "c.py"]
certain = [["a.py", "b.py"], ["b.py", "c.py"]]

[[rules]]
id = "a-reaches-no-c"
form = "forbid"
subject = ["a.py"]
grain = "files"
to = ["c.py"]

[[judged]]
rule = "a-reaches-no-c"
on = "tree"
verdict = "broken"
breaches = [
  { member = "a.py", reached = "c.py", chain = ["a.py", "b.py", "c.py"], certainty = "certain" },
]

[[selected]]
on = "tree"
selector = { reach = ["a.py"] }
files = ["a.py", "b.py", "c.py"]
```

```toml layer-2
delivery = "D23"
tree = { "a.py" = "import b\n" }

[[commands]]
line = 'importa why a.py --to c.py'
words = ["why", "a.py", "--to", "c.py"]
exit = 0
answer = "a sketch"
```
"#;

/// The planted case with `from` replaced by `to`, once.
pub(crate) fn planted(from: &str, to: &str) -> String {
    assert!(PLANTED.contains(from), "the planted case holds {from:?}");
    PLANTED.replacen(from, to, 1)
}

/// An implementation that crashes as it judges a rule.
pub(crate) struct Crashing;

/// An implementation that gives the model's answers, less the last breach
/// of each judgment and the last file of each set.
pub(crate) struct Fewer;

impl Implementation for Crashing {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }

    #[expect(clippy::panic, reason = "the crash is what this implementation plants")]
    fn judge(&self, _: &Graph, _: &Rule) -> Result<Judgment, Unbound> {
        panic!("a crash planted in the implementation")
    }

    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }

    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, rule)
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(rule, base, head)
    }
}

impl Implementation for Fewer {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        let mut named = Model.select(graph, selector)?;
        named.pop_last();
        Ok(named)
    }

    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        let mut judgment = Model.judge(graph, rule)?;
        judgment.breaches.pop();
        Ok(judgment)
    }

    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }

    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, rule)
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        let mut compared = Model.compare(rule, base, head)?;
        compared.pop();
        Ok(compared)
    }
}
