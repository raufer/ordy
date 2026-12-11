# U5: a YAML file, a conftest and the lock file change together

**For** a developer whose change touches a data file, a conftest, the lock file and a module at once, and for the CI that runs what the change owes. **They want** the tests that the change owes, and to know which part of the answer the pages state.

The first clause of a selection is a selector, and its first layer is that clause alone: the dependents of what the change touches, intersected with the test files, `kind:test` (1.6 of [`selector.md`](../selector.md)), asked of the base and of the head. Its claim on a possible edge is 3.9 of [`selector.md`](../selector.md): a selector asked outside a rule reads the possible graph at a positive place, as a rule's strict reading does, and follows every edge (3.7), so that a selection misses no file that the graph may reach. What `ordy impact` answers of that clause is [`impact.md`](../impact.md), whose decision is every test. The rest of a selection is what no page states: what a test was recorded opening (the YAML file), and a policy that may only widen a selection (the lock file, for which a policy may take every test).

## Layer 1: the graph and the selector

The change touches `tests/api/conftest.py`, `shop/prices.yaml`, `uv.lock` and `shop/rates.py`, and adds a test, `tests/api/test_orders.py`. Each graph says `kinds = "read"`: its test files are those that its paths give, each standing under the folder `tests`, the conftest among them (1.21 of [`graph.md`](../graph.md)). Every test below `tests/api/` reaches its conftest by an edge of its own, since it stands in the conftest's scope (2.64 of [`graph.md`](../graph.md)). `tests/test_rates.py` loads `shop/rates.py` by a name computed when it runs, so that edge is possible.

- On the base, the clause selects `tests/api/test_api.py`, which reaches the conftest, `tests/test_rates.py`, which may reach `shop/rates.py`, and the conftest itself, a test file that the change touches.
- On the head, it selects the new `tests/api/test_orders.py` too.
- No test reaches `shop/prices.yaml` or `uv.lock` by an edge: `shop/prices.py` opens the YAML file as data, and nothing loads the lock file.

Sketches:

- **Sketch, [`selector.md`](../selector.md) 5:** what `changed:` names as a selector; here what the change touches, which is 2.1 of [`impact.md`](../impact.md) for the Python files, is written out as paths.
- **Sketch, [`impact.md`](../impact.md) 6:** a test selected because its recording says that it opened `shop/prices.yaml`, and a policy that widens the selection for `uv.lock`.

```toml layer-1
[graphs.base]
files = [
  "shop/cart.py", "shop/ledger.py", "shop/prices.py", "shop/prices.yaml", "shop/rates.py",
  "tests/api/conftest.py", "tests/api/test_api.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py",
  "uv.lock",
]
tests = ["tests/api/conftest.py", "tests/api/test_api.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py"]
kinds = "read"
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
tests = ["tests/api/conftest.py", "tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py"]
kinds = "read"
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
selector = "dependents(//tests/api/conftest.py union //shop/prices.yaml union //uv.lock union //shop/rates.py union //tests/api/test_orders.py) intersect kind:test"
files = ["tests/api/conftest.py", "tests/api/test_api.py", "tests/test_rates.py"]

[[selected]]
on = "head"
selector = "dependents(//tests/api/conftest.py union //shop/prices.yaml union //uv.lock union //shop/rates.py union //tests/api/test_orders.py) intersect kind:test"
files = ["tests/api/conftest.py", "tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_rates.py"]
```

## Layer 2: the tests that the change can reach, and why

The head is the working tree below over the one commit of its history, which `HEAD` and `origin/main` both name, as [`check.md`](../check.md) finds a base. `crates/hosts/ordy/tests/it/impacted.rs` runs the first two lines over that history, and holds their tests to the first layer's, on the head, save two. `tests/api/conftest.py` is a test file and no test, so it stands in a chain and is not listed (1.2 of [`impact.md`](../impact.md)). And the graph of this version holds no edge by a name that `tests/test_rates.py` makes from strings as it runs (section 5 of [`graph.md`](../graph.md)), so the answer does not list it, and names `shop/rates.py` as a file that no test reaches; its decision, every test, runs it all the same (section 6 of [`impact.md`](../impact.md)).

Only `query` takes a selector, and it is quoted. Its answer is a sketch:

- **Sketch, [`output.md`](../output.md) 6.1:** the last command and its answer, since no leaf of the output page's tree is `query`.

```toml layer-2
waits_for = ["output.md 6.1", "impact.md 6", "selector.md 5"]

[tree]
"tests/api/conftest.py" = "import pytest\n\n\n@pytest.fixture\ndef client():\n    return 'api'\n"
"tests/api/test_orders.py" = "def test_place(client):\n    assert client\n"
"shop/rates.py" = "RATE = 2\n"
"shop/prices.yaml" = "coffee: 3\n"
"uv.lock" = "version = 1\n"

[history]
remote = "origin"
branch = "main"

[history.commit]
"shop/cart.py" = "from shop import prices\n"
"shop/ledger.py" = ""
"shop/prices.py" = "PRICES = open('shop/prices.yaml')\n"
"shop/prices.yaml" = "coffee: 2\n"
"shop/rates.py" = "RATE = 1\n"
"tests/api/conftest.py" = "import pytest\n"
"tests/api/test_api.py" = "def test_api():\n    assert 1\n"
"tests/test_cart.py" = "from shop import cart\n"
"tests/test_ledger.py" = "from shop import ledger\n"
"tests/test_rates.py" = "import importlib\n\nrates = importlib.import_module('shop.' + 'rates')\n"
"uv.lock" = "version = 0\n"

[[commands]]
line = "ordy impact"
words = ["impact"]
exit = 0
answer = "One line, a result: every test is to run, since no recording is read; two of the five tests are owed, `tests/api/test_api.py` by the conftest that it reaches and `tests/api/test_orders.py` as changed; each is pulled by one file; and no test reaches `shop/rates.py`."

[[commands]]
line = "ordy impact --test tests/api/test_api.py"
words = ["impact", "--test", "tests/api/test_api.py"]
exit = 0
answer = "The same, its one test with its chain: one certain hop, at import and with no line, by which pytest loads `tests/api/conftest.py`."

[[commands]]
line = "ordy query 'dependents(changed:origin/main) intersect kind:test'"
words = ["query", "dependents(changed:origin/main) intersect kind:test"]
exit = 0
answer = "Sketch: the first clause alone, in its canonical form, and the four test files that it names, the conftest among them."
```
