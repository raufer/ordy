# U9: an import-time budget

**For** the owner of a service whose start-up time matters. **They want** a bound on what the service's entry point loads at import, which an import inside a function, or an import for types only, never spends, and which a service already over it never exceeds further.

This case's central claim waits on a page: the bound counts `reach(entry, when=at-import)`, where loads `later` and names `for types only` do not count, and [`graph.md`](../graph.md) 2.6 states neither when the file that an edge loads is loaded nor by what mechanism the edge is known. Its first layer holds the bound on the graph of the edges that load at import, written out by hand.

## Layer 1: the graph of what loads at import, and its bound

`the-api-starts-light` is a bound with no subject: the reach of `hosts/api.py` holds at most four files. The base already reaches five, so the upper side is broken there, and that breach is owed. Two heads are compared with it, and the count is held as a ratchet, never above the larger of the limit and the base's count (7.3 of [`rules.md`](../rules.md)):

- `wider` adds one import at import, `shop/app.py` to `shop/report.py`: the reach holds six, more than the base's five, so its breach is new, though the base has a breach of its identity;
- `same` adds an import between two files that the API already loads, `shop/config.py` to `shop/db.py`: the reach still holds five, and its breach is owed.

The base also has `shop/app.py` import `shop/heavy.py` inside a function, which loads later, and `shop/types.py` for types only. Neither is an edge of the graphs below, which hold what loads at import alone: so neither is counted.

- **Sketch, [`graph.md`](../graph.md) 2.6:** `when` with its three points, `at-import`, `loaded` and `mentioned`, each including the one before, as a fact of an edge. Here the graphs hold the edges at import, and the two others are left out by hand.
- **Sketch, [`selector.md`](../selector.md) 5:** `when=` as an option of `reach`.

```toml layer-1
[graphs.base]
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/heavy.py", "shop/report.py", "shop/types.py"]
certain = [
  ["hosts/api.py", "shop/app.py"],
  ["shop/app.py", "shop/config.py"],
  ["shop/app.py", "shop/db.py"],
  ["shop/db.py", "shop/driver.py"],
]

[graphs.wider]
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/heavy.py", "shop/report.py", "shop/types.py"]
certain = [
  ["hosts/api.py", "shop/app.py"],
  ["shop/app.py", "shop/config.py"],
  ["shop/app.py", "shop/db.py"],
  ["shop/app.py", "shop/report.py"],
  ["shop/db.py", "shop/driver.py"],
]

[graphs.same]
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/heavy.py", "shop/report.py", "shop/types.py"]
certain = [
  ["hosts/api.py", "shop/app.py"],
  ["shop/app.py", "shop/config.py"],
  ["shop/app.py", "shop/db.py"],
  ["shop/config.py", "shop/db.py"],
  ["shop/db.py", "shop/driver.py"],
]

[[rules]]
id = "the-api-starts-light"
form = "bound"
count = { reach = ["hosts/api.py"] }
at_most = 4

[[judged]]
rule = "the-api-starts-light"
side = "upper"
on = "base"
verdict = "broken"
breaches = [
  { count = 5, counted = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py"], certainty = "certain" },
]

[[judged]]
rule = "the-api-starts-light"
side = "upper"
on = "wider"
against = "base"
verdict = "broken"
breaches = [
  { count = 6, counted = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/report.py"], certainty = "certain", state = "new" },
]

[[judged]]
rule = "the-api-starts-light"
side = "upper"
on = "same"
against = "base"
verdict = "broken"
breaches = [
  { count = 5, counted = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py"], certainty = "certain", state = "owed" },
]
```

## Layer 2: the budget, asked and held

The rule file and the answers below are sketches:

- **Sketch, [`rules.md`](../rules.md) 9:** the rule file's keys and their spelling.
- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds one leaf, `describe`.

```toml layer-2
waits_for = ["output.md 6.1", "graph.md 2.6", "selector.md 5", "rules.md 9"]

[tree]
"importa.toml" = '''
[[bound]]
id = "the-api-starts-light"
count = "reach(//hosts/api.py, when=at-import)"
max = 4
'''
"hosts/api.py" = "from shop import app\n"
"shop/app.py" = '''
from typing import TYPE_CHECKING

from shop import config, db, report

if TYPE_CHECKING:
    from shop import types


def export():
    from shop import heavy
    return heavy
'''

[[commands]]
line = "importa reach hosts/api.py --when at-import"
words = ["reach", "hosts/api.py", "--when", "at-import"]
exit = 0
answer = "Sketch: the six files that the API loads at import on the wider head, `shop/heavy.py` and `shop/types.py` not among them."

[[commands]]
line = "importa check"
words = ["check"]
exit = 4
answer = "Sketch: a refusal for the new breach of `the-api-starts-light` on its upper side: six files where the base held five and the limit is four."
```
