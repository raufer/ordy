# U3: moving import-linter's contracts

**For** a team that holds its structure in import-linter's contracts today, some of them "must not import directly". **They want** each contract said plainly as a rule, with the meaning it had, tests included.

This case's central claim waits on a page: "must not import directly" is a forbid with `direct = true`, judged on the names that import statements state and not on what a file loads, and [`rules.md`](../rules.md) section 9 and [`selector.md`](../selector.md) section 5 do not state what an import statement names, as against what a file loads. Its first layer holds the same forbid on loads, which the pages state, and shows where the two readings part.

## Layer 1: the graph and its rule

The contexts may reach the payment library, `sdk/pay/client.py`, only through billing's gateway. `checkout.py` loads the library through the gateway and names it nowhere. A test, `tests/test_checkout.py`, names the library directly to replace it with a stand-in.

- `contexts-never-load-the-sdk` forbids every file of the contexts but the gateway to reach the library. On loads it is broken, by `checkout.py`'s chain of two edges. With `direct = true` it would be kept: no import statement of `checkout.py` names the library, which is what the contract of the second layer says and what import-linter keeps.
- The test is not judged: the rule's subject holds the contexts' files and no test, as the contract's modules hold no test. The selector of the dependents of the library shows that the test does depend on it.

Sketches:

- **Sketch, [`rules.md`](../rules.md) 9:** `direct = true`, a rule's universe of files that leaves the tests out unless the rule says so, and the import of a contract into a rule that keeps its meaning. Here the subject is written out, without the test.
- **Sketch, [`selector.md`](../selector.md) 5:** `except` with a pattern of paths; here each set is written out.
- **Sketch, [`graph.md`](../graph.md) 1.4:** the edges to each package's `__init__.py`, which the graph below leaves out.

```toml layer-1
[graphs.tree]
files = [
  "contexts/billing/domain/charge.py",
  "contexts/billing/infrastructure/gateway.py",
  "contexts/orders/application/checkout.py",
  "sdk/pay/client.py",
  "tests/test_checkout.py",
]
certain = [
  ["contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"],
  ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py"],
  ["tests/test_checkout.py", "contexts/orders/application/checkout.py"],
  ["tests/test_checkout.py", "sdk/pay/client.py"],
]

[[rules]]
id = "contexts-never-load-the-sdk"
form = "forbid"
subject = { difference = [["contexts/billing/domain/charge.py", "contexts/billing/infrastructure/gateway.py", "contexts/orders/application/checkout.py"], ["contexts/billing/infrastructure/gateway.py"]] }
grain = "files"
to = ["sdk/pay/client.py"]

[[judged]]
rule = "contexts-never-load-the-sdk"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/client.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"], certainty = "certain" },
]

# The test depends on the library, and no rule here judges it.
[[selected]]
on = "tree"
selector = { dependents = ["sdk/pay/client.py"] }
files = [
  "contexts/billing/infrastructure/gateway.py",
  "contexts/orders/application/checkout.py",
  "sdk/pay/client.py",
  "tests/test_checkout.py",
]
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
