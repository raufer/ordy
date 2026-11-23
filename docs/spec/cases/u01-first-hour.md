# U1: a legacy monolith's first hour, with no rule written

**For** a maintainer of a large, old codebase who installs the program and writes no rule. **They want** the first `check` to find something true, and never to turn the first day red for what the codebase already owes.

This case's central claim waits on a page: the two rules held with no configuration, one of cycles **at import** over import statements alone and one of a **missing** import, and [`graph.md`](../graph.md) section 5 and [`rules.md`](../rules.md) section 9 state neither rule. Its first layer holds what the pages state: an acyclic rule that follows the edges up to `at-import` and of the import statement alone (1.9 of [`rules.md`](../rules.md)), judged as pairs, compared between a base and a head.

## Layer 1: the graph and its rule

The codebase is a shop of seven files and its package's `__init__.py`, which imports `cart`. Its base already holds a cycle of three files, `invoice`, `ledger` and `totals`: that cycle is owed. `ledger` loads `report` at import, and `report` loads `ledger` inside a function, later (2.6 of [`graph.md`](../graph.md)): up to `at-import` that route back is not followed, so `ledger` and `report` are no pair, on the base or on the head (3.8). Every module of the shop loads `shop/__init__.py` on its way in, by a parent package (2.7), and so reaches `cart` through it; the rule names the import statement alone, so those edges are not followed, and `cart` is in no pair. The head adds two imports: `wallet` imports `vouchers`, which closes a second cycle beside the owed one, and `invoice` imports `totals` directly, a second route inside the owed cycle.

The rule is acyclic over every file, at the grain of files: a breach is a pair of files each of which reaches the other (2.1 of [`rules.md`](../rules.md)), compared by its identity alone (7.4). So the second cycle is one new pair, which comes after the owed pairs in the order of their names, and the route inside the owed cycle makes no new pair: its pairs are owed, though one of their chains is shorter on the head.

- **Sketch, [`rules.md`](../rules.md) 9:** the rule's id, `new-cycle`, and that it is held with no configuration.
- **Sketch, [`graph.md`](../graph.md) 1.4:** that every import of the shop loads `shop/__init__.py` first; here each such edge is written out, by a parent package.
- **Sketch, [`graph.md`](../graph.md) 5:** the second rule held with no configuration, no new missing import: a name that resolves to nothing is no node of this graph.
- **Sketch, [`graph.md`](../graph.md) 5:** how a file's text is read into its edges; here each is written out, with the hop word that the order of 2.6 gives where its statement stands.

```toml layer-1
[graphs.base]
files = ["shop/__init__.py", "shop/cart.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py", "shop/vouchers.py", "shop/wallet.py"]
certain = [
  ["shop/__init__.py", "shop/cart.py"],
  ["shop/cart.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/cart.py", "shop/invoice.py"],
  ["shop/invoice.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/invoice.py", "shop/ledger.py"],
  ["shop/ledger.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/ledger.py", "shop/report.py"],
  ["shop/ledger.py", "shop/totals.py"],
  ["shop/report.py", "shop/__init__.py", "later", "parent package"],
  ["shop/report.py", "shop/ledger.py", "later"],
  ["shop/totals.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/totals.py", "shop/invoice.py"],
  ["shop/vouchers.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/vouchers.py", "shop/wallet.py"],
  ["shop/wallet.py", "shop/__init__.py", "at import", "parent package"],
]

[graphs.head]
files = ["shop/__init__.py", "shop/cart.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py", "shop/vouchers.py", "shop/wallet.py"]
certain = [
  ["shop/__init__.py", "shop/cart.py"],
  ["shop/cart.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/cart.py", "shop/invoice.py"],
  ["shop/invoice.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/invoice.py", "shop/ledger.py"],
  ["shop/invoice.py", "shop/totals.py"],
  ["shop/ledger.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/ledger.py", "shop/report.py"],
  ["shop/ledger.py", "shop/totals.py"],
  ["shop/report.py", "shop/__init__.py", "later", "parent package"],
  ["shop/report.py", "shop/ledger.py", "later"],
  ["shop/totals.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/totals.py", "shop/invoice.py"],
  ["shop/vouchers.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/vouchers.py", "shop/wallet.py"],
  ["shop/wallet.py", "shop/__init__.py", "at import", "parent package"],
  ["shop/wallet.py", "shop/vouchers.py"],
]

[[rules]]
id = "new-cycle"
form = "acyclic"
subject = ["shop/cart.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py", "shop/vouchers.py", "shop/wallet.py"]
grain = "files"
when = "at-import"
mechanisms = ["import statement"]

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

The head's tree, with no rule file and no `[tool.ordy]` table. `ledger.py` imports `report` at the top, and `report.py` imports `ledger` inside a function. The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds one leaf, `describe`.
- **Sketch, [`output.md`](../output.md) 9:** the exit status of a check whose result holds a new breach of a rule in `hold` mode (3.1 of [`record.md`](../record.md)). Its line is a result: `ok` is true, since the command ran, and its findings are in the result, each with its state. Whether such a result exits `0` is what the output page does not promise, and here it is written as `4`.

```toml layer-2
waits_for = ["output.md 6.1", "output.md 9", "graph.md 1.4", "graph.md 5", "rules.md 9"]

[tree]
"pyproject.toml" = '''
[project]
name = "shop"
version = "1.0.0"
'''
"shop/__init__.py" = "from shop import cart\n"
"shop/cart.py" = "from shop import invoice\n"
"shop/invoice.py" = "from shop import ledger, totals\n"
"shop/ledger.py" = "from shop import report, totals\n"
"shop/totals.py" = "from shop import invoice\n"
"shop/vouchers.py" = "from shop import wallet\n"
"shop/wallet.py" = "from shop import vouchers\n"
"shop/report.py" = "def monthly():\n    from shop import ledger\n    return ledger\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "Sketch: one line, a result whose four findings are the three owed pairs and one new, and whose one new finding names the pair `shop/vouchers.py` and `shop/wallet.py`, with its cycle."

[[commands]]
line = "ordy check --human"
words = ["check", "--human"]
exit = 4
answer = "Sketch: the same answer rendered for a person: the new cycle of two files, and the import that this change added."
```
