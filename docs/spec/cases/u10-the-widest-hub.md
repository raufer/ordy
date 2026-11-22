# U10: which hub widens selections most

**For** a maintainer who sees most changes owe most of the tests. **They want** to know which hub widens selections most, and what cutting one import into it would save.

The first half stands outside the core: which hub widens selections most is a ranking of the records of past runs, a query over those records and no selector of one graph, and no page states it. The second half is the what-if, a comparison of two graphs: the tree, and the tree with one import cut. Its first layer is that comparison alone.

## Layer 1: the selection, with an import and without it

`kernel/util.py` is the hub: `shop/cart.py` and `shop/ledger.py` import it, and `shop/views.py` imports `cart`. A change to the hub selects every test that reaches it: on the tree, all three. With `shop/cart.py`'s import of the hub cut, it selects `tests/test_ledger.py` alone.

- **Sketch (D18, D23):** `--cut`, which makes the second graph from the tree; here it is written out.
- **Sketch (D02, D40):** the ranking of hubs by how much each widened the selections of past runs, read from their records.

```toml layer-1
[graphs.tree]
files = ["kernel/util.py", "shop/cart.py", "shop/ledger.py", "shop/views.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]
certain = [
  ["shop/cart.py", "kernel/util.py"],
  ["shop/ledger.py", "kernel/util.py"],
  ["shop/views.py", "shop/cart.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
  ["tests/test_views.py", "shop/views.py"],
]

[graphs.cut]
files = ["kernel/util.py", "shop/cart.py", "shop/ledger.py", "shop/views.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]
certain = [
  ["shop/ledger.py", "kernel/util.py"],
  ["shop/views.py", "shop/cart.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
  ["tests/test_views.py", "shop/views.py"],
]

[[selected]]
on = "tree"
selector = { intersection = [{ dependents = ["kernel/util.py"] }, ["tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]] }
files = ["tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]

[[selected]]
on = "cut"
selector = { intersection = [{ dependents = ["kernel/util.py"] }, ["tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]] }
files = ["tests/test_ledger.py"]
```

## Layer 2: the what-if

The answers are sketches.

```toml layer-2
delivery = "D23"

[tree]
"shop/cart.py" = "from kernel import util\n"
"shop/ledger.py" = "from kernel import util\n"

[[commands]]
line = "importa dependents kernel/util.py --only kind:test"
words = ["dependents", "kernel/util.py", "--only", "kind:test"]
exit = 0
answer = "Sketch: the three tests that a change to the hub selects."

[[commands]]
line = "importa query 'dependents(kernel/util.py) intersect kind:test' --cut shop/cart.py kernel/util.py"
words = ["query", "dependents(kernel/util.py) intersect kind:test", "--cut", "shop/cart.py", "kernel/util.py"]
exit = 0
answer = "Sketch: one test, `tests/test_ledger.py`, with the import cut."
```
