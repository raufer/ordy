# U5: a YAML file, a conftest and the lock file change together

**For** a developer whose change touches a data file, a conftest and the lock file at once, and for the CI that runs what the change owes. **They want** the tests that the change owes, each with its reason, and to know which part of the answer is the graph's.

The first clause of a selection is a selector, and its first layer is that clause alone: the dependents of what the change touches, intersected with the tests, asked of the base and of the head. The rest of a selection stands outside the core, and no page states it: what a test was recorded opening (the YAML file), the policy stages that can only widen a selection (the lock file, for which a policy may take every test), and every test as the top.

## Layer 1: the graph and the selector

The change touches `tests/conftest.py`, `shop/prices.yaml` and `uv.lock`, and in it `tests/test_ledger.py` starts to use a fixture of the conftest. Every test below `tests/` reaches the conftest by an edge of its own, which is how pytest loads it.

- On the base, the clause selects `tests/api/test_api.py` and `tests/test_cart.py`, the two tests that reach the conftest.
- On the head, it selects `tests/test_ledger.py` too.
- No test reaches `shop/prices.yaml` or `uv.lock` by an edge: `shop/prices.py` opens the YAML file as data, and nothing loads the lock file.

Sketches:

- **Sketch (D19):** `changed:` and `kind:test` as atoms; here what the change touches and the tests are written out as paths. [`selector.md`](../selector.md) section 5: "An atom other than a path and a unit, such as a tag, a package that the codebase does not hold, a kind of file, or what a change touches".
- **Sketch (D24):** a conftest's scope as the edges that pytest's loading gives, which the graph below writes by hand.
- **Sketch (D26, D27):** a test selected because its recording says it opened `shop/prices.yaml`, and a policy stage that widens the selection for `uv.lock`, each stated outside the core.

```toml layer-1
[graphs.base]
files = [
  "shop/cart.py", "shop/ledger.py", "shop/prices.py", "shop/prices.yaml",
  "tests/api/test_api.py", "tests/conftest.py", "tests/test_cart.py", "tests/test_ledger.py",
  "uv.lock",
]
certain = [
  ["shop/cart.py", "shop/prices.py"],
  ["tests/api/test_api.py", "tests/conftest.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_cart.py", "tests/conftest.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
]

[graphs.head]
files = [
  "shop/cart.py", "shop/ledger.py", "shop/prices.py", "shop/prices.yaml",
  "tests/api/test_api.py", "tests/conftest.py", "tests/test_cart.py", "tests/test_ledger.py",
  "uv.lock",
]
certain = [
  ["shop/cart.py", "shop/prices.py"],
  ["tests/api/test_api.py", "tests/conftest.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_cart.py", "tests/conftest.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
  ["tests/test_ledger.py", "tests/conftest.py"],
]

[[selected]]
on = "base"
selector = { intersection = [{ dependents = ["tests/conftest.py", "shop/prices.yaml", "uv.lock"] }, ["tests/api/test_api.py", "tests/test_cart.py", "tests/test_ledger.py"]] }
files = ["tests/api/test_api.py", "tests/test_cart.py"]

[[selected]]
on = "head"
selector = { intersection = [{ dependents = ["tests/conftest.py", "shop/prices.yaml", "uv.lock"] }, ["tests/api/test_api.py", "tests/test_cart.py", "tests/test_ledger.py"]] }
files = ["tests/api/test_api.py", "tests/test_cart.py", "tests/test_ledger.py"]
```

## Layer 2: the tests owed, and why

Only `query` takes a selector, and it is quoted. The answers are sketches.

```toml layer-2
delivery = "D25"

[tree]
"tests/conftest.py" = "import pytest\n"
"tests/test_ledger.py" = "from shop import ledger\n\ndef test_close(prices):\n    assert ledger\n"
"shop/prices.yaml" = "coffee: 3\n"
"uv.lock" = "version = 1\n"

[[commands]]
line = "importa impact"
words = ["impact"]
exit = 0
answer = "Sketch: the three tests that the change owes, each with its reason: the conftest that each reaches."

[[commands]]
line = "importa impact --test tests/test_ledger.py"
words = ["impact", "--test", "tests/test_ledger.py"]
exit = 0
answer = "Sketch: the chain from the test to the conftest, an edge that the change added."

[[commands]]
line = "importa query 'dependents(changed:origin/main) intersect kind:test'"
words = ["query", "dependents(changed:origin/main) intersect kind:test"]
exit = 0
answer = "Sketch: the first clause alone, in its canonical form, and the three tests."
```
