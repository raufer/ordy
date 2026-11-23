# U9: an import-time budget

**For** the owner of a service whose start-up time matters. **They want** a bound on what the service's entry point loads at import by its statements, which a route through an import inside a function, or an import for types only, does not reach, since such a route is not followed up to `at-import`; and which a service already over it never exceeds further.

The bound counts the reach of the entry point followed up to `at-import` (3.7 of [`selector.md`](../selector.md)), which follows no edge that loads later and none for types only (2.8 of [`graph.md`](../graph.md)): the top-level statements of each file on the route (2.6), which a run of Python need not load in full, nor load alone. Its first layer holds the bound on a graph of every edge, each with its hop word.

## Layer 1: the graph, each edge with its hop word, and its bound

`the-api-starts-light` is a bound with no subject: the reach of `hosts/api.py` up to `at-import` holds at most four files. The base already reaches six, so the upper side is broken there, and that breach is owed. Two heads are compared with it, and the count is held as a ratchet, never above the larger of the limit and the base's count (7.3 of [`rules.md`](../rules.md)):

- `wider` adds one import at import, `shop/app.py` to `shop/report.py`: the reach holds seven, more than the base's six, so its breach is new, though the base has a breach of its identity;
- `same` adds an import between two files that the API already loads, `shop/config.py` to `shop/db.py`: the reach still holds six, and its breach is owed.

The base also has `shop/app.py` import, by the order of 2.6 of [`graph.md`](../graph.md): `shop/fmt.py` in a class body, at import; `shop/heavy.py` inside a function, later; `shop/sheet.py` in a class body inside that function, later, since a function's body encloses it; `shop/stubs.py` under `if TYPE_CHECKING:` inside that function, for types only, which comes first in the order; and `shop/types.py` for types only. Each is an edge of the graphs below, and a route through a hop that loads later or one for types only is not followed up to `at-import`, which follows a route only where every hop loads at import (3.8): so `shop/fmt.py` is counted, and none of the other four. Up to `loaded` the reach of `hosts/api.py` holds `shop/heavy.py` and `shop/sheet.py` too, and neither file for types only; asked with no point, outside a rule, it follows every edge, and holds all five.

- **Sketch, [`graph.md`](../graph.md) 5:** how a file's text is read into its edges; here each is written out, with the hop word that the order of 2.6 gives where its statement stands.
- **Sketch, [`selector.md`](../selector.md) 5:** how a reach's point is spelled in a rule file's selector, `when=at-import`.

```toml layer-1
[graphs.base]
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py", "shop/heavy.py", "shop/report.py", "shop/sheet.py", "shop/stubs.py", "shop/types.py"]
certain = [
  ["hosts/api.py", "shop/app.py"],
  ["shop/app.py", "shop/config.py"],
  ["shop/app.py", "shop/db.py"],
  ["shop/app.py", "shop/fmt.py"],
  ["shop/app.py", "shop/heavy.py", "later"],
  ["shop/app.py", "shop/sheet.py", "later"],
  ["shop/app.py", "shop/stubs.py", "for types only"],
  ["shop/app.py", "shop/types.py", "for types only"],
  ["shop/db.py", "shop/driver.py"],
]

[graphs.wider]
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py", "shop/heavy.py", "shop/report.py", "shop/sheet.py", "shop/stubs.py", "shop/types.py"]
certain = [
  ["hosts/api.py", "shop/app.py"],
  ["shop/app.py", "shop/config.py"],
  ["shop/app.py", "shop/db.py"],
  ["shop/app.py", "shop/fmt.py"],
  ["shop/app.py", "shop/heavy.py", "later"],
  ["shop/app.py", "shop/report.py"],
  ["shop/app.py", "shop/sheet.py", "later"],
  ["shop/app.py", "shop/stubs.py", "for types only"],
  ["shop/app.py", "shop/types.py", "for types only"],
  ["shop/db.py", "shop/driver.py"],
]

[graphs.same]
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py", "shop/heavy.py", "shop/report.py", "shop/sheet.py", "shop/stubs.py", "shop/types.py"]
certain = [
  ["hosts/api.py", "shop/app.py"],
  ["shop/app.py", "shop/config.py"],
  ["shop/app.py", "shop/db.py"],
  ["shop/app.py", "shop/fmt.py"],
  ["shop/app.py", "shop/heavy.py", "later"],
  ["shop/app.py", "shop/sheet.py", "later"],
  ["shop/app.py", "shop/stubs.py", "for types only"],
  ["shop/app.py", "shop/types.py", "for types only"],
  ["shop/config.py", "shop/db.py"],
  ["shop/db.py", "shop/driver.py"],
]

[[rules]]
id = "the-api-starts-light"
form = "bound"
count = { reach = ["hosts/api.py"], when = "at-import" }
at_most = 4

[[judged]]
rule = "the-api-starts-light"
side = "upper"
on = "base"
verdict = "broken"
breaches = [
  { count = 6, counted = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py"], certainty = "certain" },
]

[[judged]]
rule = "the-api-starts-light"
side = "upper"
on = "wider"
against = "base"
verdict = "broken"
breaches = [
  { count = 7, counted = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py", "shop/report.py"], certainty = "certain", state = "new" },
]

[[judged]]
rule = "the-api-starts-light"
side = "upper"
on = "same"
against = "base"
verdict = "broken"
breaches = [
  { count = 6, counted = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py"], certainty = "certain", state = "owed" },
]

# What the API loads at import on the wider head, as the first command asks it.
[[selected]]
on = "wider"
selector = { reach = ["hosts/api.py"], when = "at-import" }
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py", "shop/report.py"]

# Up to `loaded`, the imports inside the function are followed, and neither import for types only.
[[selected]]
on = "wider"
selector = { reach = ["hosts/api.py"], when = "loaded" }
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py", "shop/heavy.py", "shop/report.py", "shop/sheet.py"]

# Asked with no point, the reach follows every edge.
[[selected]]
on = "wider"
selector = { reach = ["hosts/api.py"] }
files = ["hosts/api.py", "shop/app.py", "shop/config.py", "shop/db.py", "shop/driver.py", "shop/fmt.py", "shop/heavy.py", "shop/report.py", "shop/sheet.py", "shop/stubs.py", "shop/types.py"]
```

## Layer 2: the budget, asked and held

The rule file and the answers below are sketches:

- **Sketch, [`rules.md`](../rules.md) 9:** the rule file's keys and their spelling.
- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds two leaves, `describe` and `profile`, and neither is a command below.
- **Sketch, [`output.md`](../output.md) 9:** the exit status of a check whose result holds a new breach of a rule in `hold` mode (3.1 of [`record.md`](../record.md)). Its line is a result: `ok` is true, since the command ran, and its findings are in the result, each with its state. Whether such a result exits `0` is what the output page does not promise, and here it is written as `4`.

```toml layer-2
waits_for = ["output.md 6.1", "output.md 9", "graph.md 5", "selector.md 5", "rules.md 9"]

[tree]
"ordy.toml" = '''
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


class Report:
    from shop import fmt


def export():
    from shop import heavy
    if TYPE_CHECKING:
        from shop import stubs

    class Sheet:
        from shop import sheet

    return heavy
'''

[[commands]]
line = "ordy reach hosts/api.py --when at-import"
words = ["reach", "hosts/api.py", "--when", "at-import"]
exit = 0
answer = "Sketch: the seven files that the API loads at import on the wider head, `shop/fmt.py` among them, and `shop/heavy.py`, `shop/sheet.py`, `shop/stubs.py` and `shop/types.py` not."

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "Sketch: a result whose findings hold the new breach of `the-api-starts-light` on its upper side: seven files where the base held six and the limit is four."
```
