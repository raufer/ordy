# U1: a legacy monolith's first hour, with no rule written

**For** a maintainer of a large, old codebase who installs the program and writes no rule. **They want** the first `check` to find something true, and never to turn the first day red for what the codebase already owes.

This case's central claim waits on a page: the two default rules count cycles **at import**, over import statements alone, and a **missing** import, and no page states either yet. Its first layer holds what the pages state: an acyclic rule, judged as pairs, compared between a base and a head.

## Layer 1: the graph and its rule

The codebase is a shop of five files. Its base already holds a cycle of three files, `invoice`, `ledger` and `totals`: that cycle is owed. The head adds two imports: `coupon` imports `cart`, which closes a second cycle beside the owed one, and `invoice` imports `totals` directly, a second route inside the owed cycle.

The rule is acyclic over every file, at the grain of files: a breach is a pair of files each of which reaches the other (2.1 of [`rules.md`](../rules.md)), compared by its identity alone (7.4). So the second cycle is one new pair, and the route inside the owed cycle makes no new pair: its pairs are owed, though one of their chains is shorter on the head.

- **Sketch (D57):** the rule's id, `new-cycle`, and that it is held with no configuration. No page states a default rule.
- **Sketch (D07, D19):** the graph below holds only the edges that load at import, of import statements. [`graph.md`](../graph.md) 2.6 states neither when the file that an edge loads is loaded nor by what mechanism an edge is known, so `report.py`'s import inside a function, which loads later, is left out of the graph by hand here, and so are the edges to `shop/__init__.py`, which every import of the shop loads first: what loading a module loads besides it is not promised either (1.4).
- **Sketch (D14, D57):** the second default rule, no new missing import. [`graph.md`](../graph.md) section 5 does not promise a node that is not a file, so a name that resolves to nothing is no edge of this graph.

```toml layer-1
[graphs.base]
files = ["shop/cart.py", "shop/coupon.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py"]
certain = [
  ["shop/cart.py", "shop/coupon.py"],
  ["shop/cart.py", "shop/invoice.py"],
  ["shop/invoice.py", "shop/ledger.py"],
  ["shop/ledger.py", "shop/totals.py"],
  ["shop/totals.py", "shop/invoice.py"],
]

[graphs.head]
files = ["shop/cart.py", "shop/coupon.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py"]
certain = [
  ["shop/cart.py", "shop/coupon.py"],
  ["shop/cart.py", "shop/invoice.py"],
  ["shop/coupon.py", "shop/cart.py"],
  ["shop/invoice.py", "shop/ledger.py"],
  ["shop/invoice.py", "shop/totals.py"],
  ["shop/ledger.py", "shop/totals.py"],
  ["shop/totals.py", "shop/invoice.py"],
]

[[rules]]
id = "new-cycle"
form = "acyclic"
subject = ["shop/cart.py", "shop/coupon.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py"]
grain = "files"

# The base owes the three pairs of its one cycle.
[[judged]]
rule = "new-cycle"
on = "base"
verdict = "broken"
breaches = [
  { first = "shop/invoice.py", second = "shop/ledger.py", there = ["shop/invoice.py", "shop/ledger.py"], back = ["shop/ledger.py", "shop/totals.py", "shop/invoice.py"], certainty = "certain" },
  { first = "shop/invoice.py", second = "shop/totals.py", there = ["shop/invoice.py", "shop/ledger.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py"], certainty = "certain" },
  { first = "shop/ledger.py", second = "shop/totals.py", there = ["shop/ledger.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py", "shop/ledger.py"], certainty = "certain" },
]

# The second cycle is one new pair; the shorter route inside the owed cycle is owed.
[[judged]]
rule = "new-cycle"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { first = "shop/cart.py", second = "shop/coupon.py", there = ["shop/cart.py", "shop/coupon.py"], back = ["shop/coupon.py", "shop/cart.py"], certainty = "certain", state = "new" },
  { first = "shop/invoice.py", second = "shop/ledger.py", there = ["shop/invoice.py", "shop/ledger.py"], back = ["shop/ledger.py", "shop/totals.py", "shop/invoice.py"], certainty = "certain", state = "owed" },
  { first = "shop/invoice.py", second = "shop/totals.py", there = ["shop/invoice.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py"], certainty = "certain", state = "owed" },
  { first = "shop/ledger.py", second = "shop/totals.py", there = ["shop/ledger.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py", "shop/ledger.py"], certainty = "certain", state = "owed" },
]
```

## Layer 2: the first minute

The head's tree, with no rule file and no `[tool.importa]` table. `report.py` imports `ledger` inside a function, which a cycle at import does not count. The answers are sketches: no command of this version is `check`, and the output page states the line's envelope and the exit class `4`, `refused`, but no result or reason of `check`.

```toml layer-2
delivery = "D57"

[tree]
"pyproject.toml" = '''
[project]
name = "shop"
version = "1.0.0"
'''
"shop/__init__.py" = ""
"shop/cart.py" = "from shop import coupon, invoice\n"
"shop/coupon.py" = "from shop import cart\n"
"shop/invoice.py" = "from shop import ledger, totals\n"
"shop/ledger.py" = "from shop import totals\n"
"shop/totals.py" = "from shop import invoice\n"
"shop/report.py" = "def monthly():\n    from shop import ledger\n    return ledger\n"

[[commands]]
line = "importa check"
words = ["check"]
exit = 4
answer = "Sketch: one line, a refusal of the code `refused`, whose details name the one new pair, `shop/cart.py` and `shop/coupon.py`, with its cycle, and say that two default rules were held against the base."

[[commands]]
line = "importa check --human"
words = ["check", "--human"]
exit = 4
answer = "Sketch: the same answer rendered for a person: the new cycle of two files, the import that this change added, and what to run next."
```
