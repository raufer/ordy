# U8: rules beyond the four primitives

**For** a team whose structural rules are hand-written tests today: "each router is mounted by exactly one host", "nothing is unused". **They want** each said as a declaration, and to know plainly what a declaration still cannot say.

## Layer 1: a two-sided bound, and a bound of zero

`one-host-per-router` is a bound for each router, a member at the grain of files, whose count is the hosts among the router's dependents, with both sides: at least one, at most one. A bound with both sides is two rules, one for each side, each with its own breaches, verdict and sign, and the id of each is the bound's with its side (1.8 of [`rules.md`](../rules.md)). Here `orders` is mounted by both hosts, which breaks the upper side, and `users` by none, which breaks the lower side; `billing` keeps both.

`nothing-unused` is a bound with no subject, at most zero, on the files that neither host nor any test reaches: `users`' router and the legacy module it loads.

The thing that still cannot be said in a declaration: "each adapter loads its own port" pairs the members of two sets one by one, and a rule has one member in hand, `self`, and no second variable to pair it with. That is a join, and it goes to a program over the graph.

Sketches:

- **Sketch (D19, D20b):** `importers(self)`, which names the files whose import statements name the router, and `units(…)` of them intersected with the hosts' units. [`selector.md`](../selector.md) section 5 does not promise "What an import statement names, as against what a file loads", nor "The units that hold the files of a set, and the files of a set of units, as operators". Here the count is the hosts' files among `dependents(self)`, what loads the router, which is the same set on this graph.
- **Sketch (D19):** `tag:router`, `tag:entrypoint`, `kind:source` and `kind:test`; here each set is written out ([`selector.md`](../selector.md) section 5).
- **Sketch (D32a):** `each`, `min` and `max` as a rule file's keys, and how the id of each side is spelled ([`rules.md`](../rules.md) section 9).

```toml layer-1
[graphs.tree]
files = [
  "contexts/billing/api/router.py",
  "contexts/orders/api/router.py",
  "contexts/users/api/router.py",
  "contexts/users/legacy.py",
  "hosts/web/main.py",
  "hosts/worker/main.py",
  "kernel/app.py",
  "tests/test_billing.py",
]
certain = [
  ["contexts/billing/api/router.py", "kernel/app.py"],
  ["contexts/orders/api/router.py", "kernel/app.py"],
  ["contexts/users/api/router.py", "contexts/users/legacy.py"],
  ["hosts/web/main.py", "contexts/billing/api/router.py"],
  ["hosts/web/main.py", "contexts/orders/api/router.py"],
  ["hosts/worker/main.py", "contexts/orders/api/router.py"],
  ["tests/test_billing.py", "contexts/billing/api/router.py"],
]

[[rules]]
id = "one-host-per-router"
form = "bound"
subject = ["contexts/billing/api/router.py", "contexts/orders/api/router.py", "contexts/users/api/router.py"]
grain = "files"
count = { intersection = [{ dependents = "self" }, ["hosts/web/main.py", "hosts/worker/main.py"]] }
at_least = 1
at_most = 1

[[rules]]
id = "nothing-unused"
form = "bound"
count = { difference = [
  [
    "contexts/billing/api/router.py", "contexts/orders/api/router.py", "contexts/users/api/router.py", "contexts/users/legacy.py",
    "hosts/web/main.py", "hosts/worker/main.py", "kernel/app.py", "tests/test_billing.py",
  ],
  { reach = ["hosts/web/main.py", "hosts/worker/main.py", "tests/test_billing.py"] },
] }
at_most = 0

[[judged]]
rule = "one-host-per-router"
side = "lower"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/users/api/router.py", count = 0, lacks = 1, certainty = "certain" },
]

[[judged]]
rule = "one-host-per-router"
side = "upper"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/orders/api/router.py", count = 2, counted = ["hosts/web/main.py", "hosts/worker/main.py"], certainty = "certain" },
]

[[judged]]
rule = "nothing-unused"
side = "upper"
on = "tree"
verdict = "broken"
breaches = [
  { count = 2, counted = ["contexts/users/api/router.py", "contexts/users/legacy.py"], certainty = "certain" },
]
```

## Layer 2: the declarations, checked

The rule file is a sketch of D32a's keys; the answers are sketches.

```toml layer-2
delivery = "D20b"

[tree]
"importa.toml" = '''
[[bound]]
id = "one-host-per-router"
each = "tag:router"
count = "unit:hosts/* intersect units(importers(self))"
min = 1
max = 1

[[bound]]
id = "nothing-unused"
count = "kind:source except reach(tag:entrypoint union kind:test)"
max = 0

[[tags]]
name = "router"
match = "contexts/*/api/router.py"

[[tags]]
name = "entrypoint"
match = "hosts/*/main.py"
'''
"hosts/web/main.py" = "from contexts.billing.api import router as billing\nfrom contexts.orders.api import router as orders\n"
"hosts/worker/main.py" = "from contexts.orders.api import router\n"

[[commands]]
line = "importa check"
words = ["check"]
exit = 4
answer = "Sketch: three breaches: `orders` mounted twice, on the upper side of `one-host-per-router`; `users` mounted by no host, on its lower side; and two files unused."

[[commands]]
line = "importa explain one-host-per-router"
words = ["explain", "one-host-per-router"]
exit = 0
answer = "Sketch: the bound, its two sides as two rules with two ids, and the sign of each."
```
