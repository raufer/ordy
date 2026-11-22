# U9: an import-time budget

**For** the owner of a service whose start-up time matters. **They want** a bound on what the service's entry point loads at import, which an import inside a function, or an import for types only, never spends.

This case's central claim waits on a page: the bound counts `reach(entry, when=at-import)`, where loads `later` and names `for types only` do not count, and [`graph.md`](../graph.md) 2.6 states no `when`: "An edge carries two more facts: when the file that it loads is loaded, and by what mechanism the edge is known. This version states neither." Its first layer holds the bound on the graph of the edges that load at import, written out by hand.

## Layer 1: the graph of what loads at import, and its bound

`the-api-starts-light` is a bound with no subject: the reach of `hosts/api.py` holds at most four files. On the base it holds four, and the bound is kept. The head adds one import at import, `shop/app.py` to `shop/report.py`, which loads `shop/charts.py`: the reach holds six, and the upper side is broken by a new breach (7.2 and 7.3 of [`rules.md`](../rules.md)), proved by the count and the files counted.

The head also has `shop/app.py` import `shop/heavy.py` inside a function, which loads later, and `shop/types.py` for types only. Neither is an edge of the graph below, which holds what loads at import alone: so neither is counted.

- **Sketch (D07, D19, D20b):** `when` with its three points, `at-import`, `loaded` and `mentioned`, each including the one before, as a fact of an edge and an option of `reach`. Here the graph holds the edges at import, and the two others are left out by hand.

```toml layer-1
[graphs.base]
files = ["hosts/api.py", "shop/app.py", "shop/charts.py", "shop/config.py", "shop/db.py", "shop/heavy.py", "shop/report.py", "shop/types.py"]
certain = [
  ["hosts/api.py", "shop/app.py"],
  ["shop/app.py", "shop/config.py"],
  ["shop/app.py", "shop/db.py"],
  ["shop/report.py", "shop/charts.py"],
]

[graphs.head]
files = ["hosts/api.py", "shop/app.py", "shop/charts.py", "shop/config.py", "shop/db.py", "shop/heavy.py", "shop/report.py", "shop/types.py"]
certain = [
  ["hosts/api.py", "shop/app.py"],
  ["shop/app.py", "shop/config.py"],
  ["shop/app.py", "shop/db.py"],
  ["shop/app.py", "shop/report.py"],
  ["shop/report.py", "shop/charts.py"],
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
verdict = "kept"
breaches = []

[[judged]]
rule = "the-api-starts-light"
side = "upper"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { count = 6, counted = ["hosts/api.py", "shop/app.py", "shop/charts.py", "shop/config.py", "shop/db.py", "shop/report.py"], certainty = "certain", state = "new" },
]
```

## Layer 2: the budget, asked and held

The answers are sketches.

```toml layer-2
delivery = "D20b"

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
answer = "Sketch: the six files that the API loads at import, `shop/heavy.py` and `shop/types.py` not among them."

[[commands]]
line = "importa check"
words = ["check"]
exit = 4
answer = "Sketch: a refusal for the new breach of `the-api-starts-light` on its upper side: six files where the limit is four."
```
