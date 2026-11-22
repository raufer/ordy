# U3: moving import-linter's contracts

**For** a team that holds its structure in import-linter's contracts today, some of them "must not import directly". **They want** each contract said plainly as a rule, with the meaning it had, tests included.

"Must not import directly" is a forbid with `direct = true`, which judges what a member names, the module that one of its import statements names, and not what it loads (1.13 of [`rules.md`](../rules.md)); and a rule judges the source files alone unless it says that it judges the tests too (1.11), as a contract judges no module outside its root packages. What still waits on a page is the import of the contract itself: [`rules.md`](../rules.md) section 9 promises neither how a rule is declared nor a universe other than the source files and the files of both kinds, such as the root packages that a contract names. Its first layer holds the forbid on loads and with `direct = true`, and shows where the two readings part.

## Layer 1: the graph and its rules

The contexts may reach the payment library, the package `sdk/pay`, only through billing's gateway. `checkout.py` loads the library through the gateway and names it nowhere. A test, `tests/test_checkout.py`, names the library's client directly, to replace it with a stand-in. The gateway and the test each load the package's `__init__.py` on the way to the client, by a parent package (2.7 of [`graph.md`](../graph.md)), and neither names it (2.13).

Each rule's subject is every file but the gateway and the library, the test among them:

- `only-the-gateway-loads-the-sdk` forbids them to reach a file of the library. It is broken by `checkout.py`, which reaches both of the library's files through the gateway. It says nothing of tests, so it judges the source files alone (1.11 of [`rules.md`](../rules.md)), and the test, which reaches the library too, is no member.
- `only-the-gateway-names-the-sdk` is the same forbid with `direct = true`, and it is kept: no import statement of `checkout.py` names the library. This is what the contract of the second layer says, and what import-linter keeps.
- `only-the-gateway-names-the-sdk-tests-included` is that forbid judging the tests too, and the test breaks it, by the client that it names; it names no `__init__.py` of the library, which it loads on the way.

The selector of the dependents of the library, asked outside a rule, names the test, which depends on it (1.7 of [`selector.md`](../selector.md)); the test's imports are `checkout.py` and the client alone (3.10).

Sketches:

- **Sketch, [`rules.md`](../rules.md) 9:** the import of a contract into a rule that keeps its meaning, by writing import-linter's universe, the root packages, into the rule; and how `direct` and the tests are spelled in a rule file. Here each rule is written in the pages' words.
- **Sketch, [`selector.md`](../selector.md) 5:** `except` with a pattern of paths; here each set is written out.
- **Sketch, [`graph.md`](../graph.md) 1.4:** the edges to the contexts' packages' `__init__.py`, which the graph below leaves out, and that the package `sdk/pay` holds its two files; here the library's edges are written out.

```toml layer-1
[graphs.tree]
files = [
  "contexts/billing/domain/charge.py",
  "contexts/billing/infrastructure/gateway.py",
  "contexts/orders/application/checkout.py",
  "sdk/pay/__init__.py",
  "sdk/pay/client.py",
  "tests/test_checkout.py",
]
tests = ["tests/test_checkout.py"]
certain = [
  ["contexts/billing/infrastructure/gateway.py", "sdk/pay/__init__.py", "at import", "parent package"],
  ["contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"],
  ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py"],
  ["tests/test_checkout.py", "contexts/orders/application/checkout.py"],
  ["tests/test_checkout.py", "sdk/pay/__init__.py", "at import", "parent package"],
  ["tests/test_checkout.py", "sdk/pay/client.py"],
]

[[rules]]
id = "only-the-gateway-loads-the-sdk"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "tests/test_checkout.py"]
grain = "files"
to = ["sdk/pay/__init__.py", "sdk/pay/client.py"]

[[rules]]
id = "only-the-gateway-names-the-sdk"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "tests/test_checkout.py"]
grain = "files"
to = ["sdk/pay/__init__.py", "sdk/pay/client.py"]
direct = true

[[rules]]
id = "only-the-gateway-names-the-sdk-tests-included"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "tests/test_checkout.py"]
grain = "files"
to = ["sdk/pay/__init__.py", "sdk/pay/client.py"]
direct = true
tests = true

# On loads, checkout reaches both files of the library; the test is not judged.
[[judged]]
rule = "only-the-gateway-loads-the-sdk"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/__init__.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/__init__.py"], certainty = "certain" },
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/client.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"], certainty = "certain" },
]

# What checkout names is the gateway alone, as import-linter keeps the contract.
[[judged]]
rule = "only-the-gateway-names-the-sdk"
on = "tree"
verdict = "kept"
breaches = []

# The test names the client, and loads the package's __init__.py by a parent package, never named.
[[judged]]
rule = "only-the-gateway-names-the-sdk-tests-included"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tests/test_checkout.py", reached = "sdk/pay/client.py", chain = ["tests/test_checkout.py", "sdk/pay/client.py"], certainty = "certain" },
]

# The test depends on the library, and the first two rules do not judge it.
[[selected]]
on = "tree"
selector = { dependents = ["sdk/pay/__init__.py", "sdk/pay/client.py"] }
files = [
  "contexts/billing/infrastructure/gateway.py",
  "contexts/orders/application/checkout.py",
  "sdk/pay/__init__.py",
  "sdk/pay/client.py",
  "tests/test_checkout.py",
]

# What the test names: checkout and the client, and not the package it loads on the way.
[[selected]]
on = "tree"
selector = { imports = ["tests/test_checkout.py"] }
files = ["contexts/orders/application/checkout.py", "sdk/pay/client.py"]
```

## Layer 2: the contract file, moved

The contract file is import-linter's own form, and import-linter keeps it on this tree: `checkout.py` names no module of `sdk.pay`, its import of the library is indirect, and `tests` is no root package, so the test is not judged. The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds one leaf, `describe`.

```toml layer-2
waits_for = ["output.md 6.1", "graph.md 1.4", "rules.md 9", "selector.md 5"]

[tree]
".importlinter" = '''
[importlinter]
root_packages =
    contexts
    sdk

[importlinter:contract:sdk]
name = Contexts never import the payment library directly
type = forbidden
source_modules =
    contexts.billing.domain
    contexts.orders
forbidden_modules =
    sdk.pay
allow_indirect_imports = True
'''
"contexts/__init__.py" = ""
"contexts/billing/__init__.py" = ""
"contexts/billing/domain/__init__.py" = ""
"contexts/billing/domain/charge.py" = "TOTAL = 0\n"
"contexts/billing/infrastructure/__init__.py" = ""
"contexts/billing/infrastructure/gateway.py" = "from sdk.pay import client\n"
"contexts/orders/__init__.py" = ""
"contexts/orders/application/__init__.py" = ""
"contexts/orders/application/checkout.py" = "from contexts.billing.infrastructure import gateway\n"
"sdk/__init__.py" = ""
"sdk/pay/__init__.py" = ""
"sdk/pay/client.py" = "TIMEOUT = 5\n"
"tests/test_checkout.py" = "from contexts.orders.application import checkout\nfrom sdk.pay import client\n"

[[commands]]
line = "importa check"
words = ["check"]
exit = 0
answer = "Sketch: the contract read in place, in a compatible reading, and kept, as import-linter keeps it."

[[commands]]
line = "importa rules migrate"
words = ["rules", "migrate"]
exit = 0
answer = "Sketch: the rule file written from the contract: a forbid with `direct = true`, and the universe that import-linter judged, so that the meaning is kept."
```
