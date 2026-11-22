# U3: moving import-linter's contracts

**For** a team that holds its structure in import-linter's contracts today, some of them "must not import directly". **They want** each contract said plainly as a rule, with the meaning it had, tests included.

This case's central claim waits on a page: "must not import directly" is a forbid with `direct = true`, judged on the names that import statements state and not on what a file loads, and [`rules.md`](../rules.md) section 9 does not promise "A forbid that judges what an import statement names, as against what a file loads". Its first layer holds the same forbid on loads, which the pages state, and shows where the two readings part.

## Layer 1: the graph and its rule

The contexts may reach the payment SDK, `sdk/pay/client.py`, only through billing's gateway. `checkout.py` loads the SDK through the gateway and names it nowhere. A test, `tests/test_checkout.py`, names the SDK directly to replace it with a stand-in.

- `contexts-never-load-the-sdk` forbids every file of the contexts but the gateway to reach the SDK. On loads it is broken, by `checkout.py`'s chain of two edges. With `direct = true` it would be kept: no import statement of `checkout.py` names the SDK.
- The test is not judged: the rule's subject holds the contexts' files and no test. The selector of the dependents of the SDK shows that the test does depend on it.

Sketches:

- **Sketch (D20a, D21):** `direct = true`, and the import of a contract into a rule that keeps its meaning. [`rules.md`](../rules.md) section 9 and [`selector.md`](../selector.md) section 5: "What an import statement names, as against what a file loads".
- **Sketch (D15, D20a):** that a rule judges source files alone unless it says otherwise, and that a file is a test by its path. No page states a rule's universe: here the subject is written out, without the test.
- **Sketch (D19):** `ext:` for the SDK, and `except` with a pattern. Here the SDK is a file and the sets are written out ([`selector.md`](../selector.md) section 5).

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

# The test depends on the SDK, and no rule here judges it.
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

The contract file is import-linter's own form. The answers are sketches.

```toml layer-2
delivery = "D21"

[tree]
".importlinter" = '''
[importlinter]
root_packages = contexts

[importlinter:contract:sdk]
name = Contexts never import the payment SDK directly
type = forbidden
source_modules = contexts
forbidden_modules = sdk.pay
allow_indirect_imports = True
ignore_imports = contexts.billing.infrastructure.gateway -> sdk.pay.client
'''
"contexts/orders/application/checkout.py" = "from contexts.billing.infrastructure import gateway\n"
"contexts/billing/infrastructure/gateway.py" = "from sdk.pay import client\n"
"tests/test_checkout.py" = "from sdk.pay import client\nfrom contexts.orders.application import checkout\n"

[[commands]]
line = "importa check"
words = ["check"]
exit = 0
answer = "Sketch: the contract read in place, in a compatible reading, and kept, since `checkout.py` names no module of the SDK and the test is outside `contexts`."

[[commands]]
line = "importa rules migrate"
words = ["rules", "migrate"]
exit = 0
answer = "Sketch: the rule file written from the contract: a forbid with `direct = true`, and the universe that import-linter judged, so that the meaning is kept."
```
