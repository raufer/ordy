# U1: a legacy monolith's first hour, with no rule written

**For** a maintainer of a large, old codebase who installs the program and writes no rule. **They want** the first `check` to find something true, and never to turn the first day red for what the codebase already owes.

This case's central claim waits on a page: the two rules held with no configuration count cycles **at import**, over import statements alone, and a **missing** import, and [`graph.md`](../graph.md) 2.6 and section 5, and [`rules.md`](../rules.md) section 9, state none of it. Its first layer holds what the pages state: an acyclic rule, judged as pairs, compared between a base and a head.

## Layer 1: the graph and its rule

The codebase is a shop of seven files. Its base already holds a cycle of three files, `invoice`, `ledger` and `totals`: that cycle is owed. The head adds two imports: `wallet` imports `vouchers`, which closes a second cycle beside the owed one, and `invoice` imports `totals` directly, a second route inside the owed cycle.

The rule is acyclic over every file, at the grain of files: a breach is a pair of files each of which reaches the other (2.1 of [`rules.md`](../rules.md)), compared by its identity alone (7.4). So the second cycle is one new pair, which comes after the owed pairs in the order of their names, and the route inside the owed cycle makes no new pair: its pairs are owed, though one of their chains is shorter on the head.

- **Sketch, [`rules.md`](../rules.md) 9:** the rule's id, `new-cycle`, and that it is held with no configuration.
- **Sketch, [`graph.md`](../graph.md) 2.6:** the graph below holds only the edges that load at import, of import statements. So `report.py`'s import inside a function, which loads later, is left out of the graph by hand here.
- **Sketch, [`graph.md`](../graph.md) 1.4:** the edges to `shop/__init__.py`, which every import of the shop loads first, are left out too.
- **Sketch, [`graph.md`](../graph.md) 5:** the second rule held with no configuration, no new missing import: a name that resolves to nothing is no node of this graph.

```toml layer-1
[graphs.base]
files = ["shop/cart.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py", "shop/vouchers.py", "shop/wallet.py"]
certain = [
  ["shop/cart.py", "shop/invoice.py"],
  ["shop/invoice.py", "shop/ledger.py"],
  ["shop/ledger.py", "shop/totals.py"],
  ["shop/totals.py", "shop/invoice.py"],
  ["shop/vouchers.py", "shop/wallet.py"],
]

[graphs.head]
files = ["shop/cart.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py", "shop/vouchers.py", "shop/wallet.py"]
certain = [
  ["shop/cart.py", "shop/invoice.py"],
  ["shop/invoice.py", "shop/ledger.py"],
  ["shop/invoice.py", "shop/totals.py"],
  ["shop/ledger.py", "shop/totals.py"],
  ["shop/totals.py", "shop/invoice.py"],
  ["shop/vouchers.py", "shop/wallet.py"],
  ["shop/wallet.py", "shop/vouchers.py"],
]

[[rules]]
id = "new-cycle"
form = "acyclic"
subject = ["shop/cart.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py", "shop/vouchers.py", "shop/wallet.py"]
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

# The second cycle is one new pair, last by name; the shorter route inside the owed cycle is owed.
[[judged]]
rule = "new-cycle"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { first = "shop/invoice.py", second = "shop/ledger.py", there = ["shop/invoice.py", "shop/ledger.py"], back = ["shop/ledger.py", "shop/totals.py", "shop/invoice.py"], certainty = "certain", state = "owed" },
  { first = "shop/invoice.py", second = "shop/totals.py", there = ["shop/invoice.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py"], certainty = "certain", state = "owed" },
  { first = "shop/ledger.py", second = "shop/totals.py", there = ["shop/ledger.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py", "shop/ledger.py"], certainty = "certain", state = "owed" },
  { first = "shop/vouchers.py", second = "shop/wallet.py", there = ["shop/vouchers.py", "shop/wallet.py"], back = ["shop/wallet.py", "shop/vouchers.py"], certainty = "certain", state = "new" },
]
```

## Layer 2: the first minute

The head's tree, with no rule file and no `[tool.importa]` table. `report.py` imports `ledger` inside a function. The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds one leaf, `describe`.

```toml layer-2
waits_for = ["output.md 6.1", "graph.md 1.4", "graph.md 2.6", "graph.md 5", "rules.md 9"]

[tree]
"pyproject.toml" = '''
[project]
name = "shop"
version = "1.0.0"
'''
"shop/__init__.py" = ""
"shop/cart.py" = "from shop import invoice\n"
"shop/invoice.py" = "from shop import ledger, totals\n"
"shop/ledger.py" = "from shop import totals\n"
"shop/totals.py" = "from shop import invoice\n"
"shop/vouchers.py" = "from shop import wallet\n"
"shop/wallet.py" = "from shop import vouchers\n"
"shop/report.py" = "def monthly():\n    from shop import ledger\n    return ledger\n"

[[commands]]
line = "importa check"
words = ["check"]
exit = 4
answer = "Sketch: one line, a refusal of the code `refused`, whose details name the one new pair, `shop/vouchers.py` and `shop/wallet.py`, with its cycle."

[[commands]]
line = "importa check --human"
words = ["check", "--human"]
exit = 4
answer = "Sketch: the same answer rendered for a person: the new cycle of two files, and the import that this change added."
```
