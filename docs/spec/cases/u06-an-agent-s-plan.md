# U6: an agent's plan, edit and stop

**For** a coding agent that plans a change before it writes it, and for the harness that asks at each edit. **They want** to check a plan whose imports, and sometimes whose files, do not exist yet, and an answer at the edit in the harness's own form.

This case's central claim waits on a page: `--add`, which makes a head from the tree with an import, and its target's file, assumed into being, is no part of a page; [`graph.md`](../graph.md) section 5 does not promise how a graph is built. Its first layer holds each plan's head written out, compared with the tree as the pages state.

## Layer 1: the plan as a head

A plan is checked by assuming an import into being: the head is the tree with that import added, and with its target added too where the file does not exist yet. Two plans of one agent, on one tree, each compared with the tree as its base under `domain-loads-no-web`:

- the first adds `shop/domain/discounts.py`, which does not exist yet, imported by `shop/domain/checkout.py`. The new file is in the domain's unit. The rule is kept, with no breach;
- the second has `shop/domain/prices.py` import `shop/web/session.py`. The domain then reaches the web, by one new breach whose chain is that one edge, the shortest of the domain's files to it.

Sketches:

- **Sketch, [`graph.md`](../graph.md) 5:** `--add`, which makes such a head from the tree, the target's file included, and which graph a command asks; here each head is written out.
- **Sketch, [`selector.md`](../selector.md) 5:** that a file under `shop/domain/` is in the unit `domain`, a path that names a directory; here each unit's files are written out.

```toml layer-1
[graphs.tree]
files = ["shop/domain/checkout.py", "shop/domain/prices.py", "shop/web/session.py", "shop/web/views.py"]
certain = [
  ["shop/domain/checkout.py", "shop/domain/prices.py"],
  ["shop/web/views.py", "shop/domain/checkout.py"],
  ["shop/web/views.py", "shop/web/session.py"],
]
units = { domain = ["shop/domain/checkout.py", "shop/domain/prices.py"], web = ["shop/web/session.py", "shop/web/views.py"] }

[graphs.first-plan]
files = ["shop/domain/checkout.py", "shop/domain/discounts.py", "shop/domain/prices.py", "shop/web/session.py", "shop/web/views.py"]
certain = [
  ["shop/domain/checkout.py", "shop/domain/discounts.py"],
  ["shop/domain/checkout.py", "shop/domain/prices.py"],
  ["shop/web/views.py", "shop/domain/checkout.py"],
  ["shop/web/views.py", "shop/web/session.py"],
]
units = { domain = ["shop/domain/checkout.py", "shop/domain/discounts.py", "shop/domain/prices.py"], web = ["shop/web/session.py", "shop/web/views.py"] }

[graphs.second-plan]
files = ["shop/domain/checkout.py", "shop/domain/prices.py", "shop/web/session.py", "shop/web/views.py"]
certain = [
  ["shop/domain/checkout.py", "shop/domain/prices.py"],
  ["shop/domain/prices.py", "shop/web/session.py"],
  ["shop/web/views.py", "shop/domain/checkout.py"],
  ["shop/web/views.py", "shop/web/session.py"],
]
units = { domain = ["shop/domain/checkout.py", "shop/domain/prices.py"], web = ["shop/web/session.py", "shop/web/views.py"] }

[[rules]]
id = "domain-loads-no-web"
form = "forbid"
subject = { unit = "domain" }
grain = "units"
to = { unit = "web" }

[[judged]]
rule = "domain-loads-no-web"
on = "first-plan"
against = "tree"
verdict = "kept"
breaches = []

[[judged]]
rule = "domain-loads-no-web"
on = "second-plan"
against = "tree"
verdict = "broken"
breaches = [
  { member = "domain", reached = "shop/web/session.py", chain = ["shop/domain/prices.py", "shop/web/session.py"], certainty = "certain", state = "new" },
]
```

## Layer 2: the plan, the edit, the stop

The hook's line is one call that reads the harness's event on standard input. The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds two leaves, `describe` and `profile`, and neither is a command below.
- **Sketch, [`output.md`](../output.md) 9:** the exit status of a check whose result holds a new breach of a rule in `hold` mode (3.1 of [`record.md`](../record.md)). Its line is a result: `ok` is true, since the command ran, and its findings are in the result, each with its state. Whether such a result exits `0` is what the output page does not promise, and here it is written as `4`.

```toml layer-2
waits_for = ["output.md 6.1", "output.md 9", "graph.md 5", "selector.md 5"]

[tree]
"ordy.toml" = '''
[[forbid]]
id = "domain-loads-no-web"
from = "shop/domain"
to = "shop/web"
'''
"shop/domain/checkout.py" = "from shop.domain import prices\n"
"shop/web/views.py" = "from shop.domain import checkout\nfrom shop.web import session\n"

[[commands]]
line = "ordy check --add shop/domain/checkout.py shop/domain/discounts.py"
words = ["check", "--add", "shop/domain/checkout.py", "shop/domain/discounts.py"]
exit = 0
answer = "Sketch: the plan holds: no new breach, with the file that does not exist yet assumed into being."

[[commands]]
line = "ordy check --add shop/domain/prices.py shop/web/session.py"
words = ["check", "--add", "shop/domain/prices.py", "shop/web/session.py"]
exit = 4
answer = "Sketch: a result whose findings hold the one new breach of `domain-loads-no-web`, the assumed import its chain."

[[commands]]
line = "ordy hook edit"
words = ["hook", "edit"]
exit = 0
answer = "Sketch: the harness's own decision for the edit that writes the second plan's import, with the finding as its reason."
```
