# U5: a YAML file, a conftest and the lock file change together

**For** a developer whose change touches a data file, a conftest, the lock file and a module at once, and for the CI that runs what the change owes. **They want** the tests that the change owes, and to know which part of the answer the pages state.

The first clause of a selection is a selector, and its first layer is that clause alone: the dependents of what the change touches, intersected with the tests, asked of the base and of the head. Its claim on a possible edge waits on a page: [`selector.md`](../selector.md) 3.1 names the dependents of a set on the graph, and no page says whether a selector asked outside a rule reads the certain or the possible graph; the first layer's sets are the model's, which reads the possible graph at a positive place, as a rule's strict reading does. The rest of a selection is what no page states: what a test was recorded opening (the YAML file), a policy that may only widen a selection (the lock file, for which a policy may take every test), and every test as the top.

## Layer 1: the graph and the selector

The change touches `tests/api/conftest.py`, `shop/prices.yaml`, `uv.lock` and `shop/rates.py`, and adds a test, `tests/api/test_orders.py`. Every test below `tests/api/` reaches its conftest by an edge of its own. `tests/test_rates.py` loads `shop/rates.py` by a name computed when it runs, so that edge is possible.

- On the base, the clause selects `tests/api/test_api.py`, which reaches the conftest, and, read as a sketch, `tests/test_rates.py`, which may reach `shop/rates.py`.
- On the head, it selects the new `tests/api/test_orders.py` too.
- No test reaches `shop/prices.yaml` or `uv.lock` by an edge: `shop/prices.py` opens the YAML file as data, and nothing loads the lock file.

Sketches:

- **Sketch, [`selector.md`](../selector.md) 3.1:** which graph a selector asked outside a rule reads, the certain or the possible; the sets below read the possible graph, as the model does.
- **Sketch, [`selector.md`](../selector.md) 5:** `changed:` and `kind:test` as atoms; here what the change touches and the tests are written out as paths.
- **Sketch, [`graph.md`](../graph.md) 1.4:** a conftest's scope, which the graph below writes as an edge from each test under its folder.
- **Sketch, [`graph.md`](../graph.md) 5:** a test selected because its recording says that it opened `shop/prices.yaml`, and a policy that widens the selection for `uv.lock`.

```toml layer-1
[graphs.base]
files = [
  "shop/cart.py", "shop/ledger.py", "shop/prices.py", "shop/prices.yaml", "shop/rates.py",
  "tests/api/conftest.py", "tests/api/test_api.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py",
  "uv.lock",
]
certain = [
  ["shop/cart.py", "shop/prices.py"],
  ["tests/api/test_api.py", "tests/api/conftest.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
]
possible = [
  ["tests/test_rates.py", "shop/rates.py"],
]

[graphs.head]
files = [
  "shop/cart.py", "shop/ledger.py", "shop/prices.py", "shop/prices.yaml", "shop/rates.py",
  "tests/api/conftest.py", "tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py",
  "uv.lock",
]
certain = [
  ["shop/cart.py", "shop/prices.py"],
  ["tests/api/test_api.py", "tests/api/conftest.py"],
  ["tests/api/test_orders.py", "tests/api/conftest.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
]
possible = [
  ["tests/test_rates.py", "shop/rates.py"],
]

[[selected]]
on = "base"
selector = { intersection = [
  { dependents = ["tests/api/conftest.py", "shop/prices.yaml", "uv.lock", "shop/rates.py", "tests/api/test_orders.py"] },
  ["tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py"],
] }
files = ["tests/api/test_api.py", "tests/test_rates.py"]

[[selected]]
on = "head"
selector = { intersection = [
  { dependents = ["tests/api/conftest.py", "shop/prices.yaml", "uv.lock", "shop/rates.py", "tests/api/test_orders.py"] },
  ["tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py"],
] }
files = ["tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_rates.py"]
```

## Layer 2: the tests owed, and why

Only `query` takes a selector, and it is quoted. The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds one leaf, `describe`.

```toml layer-2
waits_for = ["output.md 6.1", "graph.md 1.4", "graph.md 5", "selector.md 3.1", "selector.md 5"]

[tree]
"tests/api/conftest.py" = "import pytest\n"
"tests/api/test_orders.py" = "def test_place(client):\n    assert client\n"
"tests/test_rates.py" = "import importlib\n\nrates = importlib.import_module('shop.' + 'rates')\n"
"shop/prices.yaml" = "coffee: 3\n"
"uv.lock" = "version = 1\n"

[[commands]]
line = "importa impact"
words = ["impact"]
exit = 0
answer = "Sketch: the three tests that the change owes, each with its reason: the conftest that two reach, and the possible edge that the third may take."

[[commands]]
line = "importa impact --test tests/test_rates.py"
words = ["impact", "--test", "tests/test_rates.py"]
exit = 0
answer = "Sketch: the chain from the test to `shop/rates.py`, one possible edge."

[[commands]]
line = "importa query 'dependents(changed:origin/main) intersect kind:test'"
words = ["query", "dependents(changed:origin/main) intersect kind:test"]
exit = 0
answer = "Sketch: the first clause alone, in its canonical form, and the three tests."
```
