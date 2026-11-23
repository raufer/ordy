# U3: moving import-linter's contracts

**For** a team that holds its structure in import-linter's contracts today, some of them "must not import directly". **They want** each contract said plainly as a rule, with the meaning it had, tests included.

"Must not import directly" is a forbid with `direct = true`, which judges what a member names, the module that one of its import statements names, and not what it loads (1.13 of [`rules.md`](../rules.md)), up to its rule's point (1.14), so that up to `loaded` an import read for types only is left out, as import-linter leaves it out when it excludes the imports under `TYPE_CHECKING`. A rule judges the source files alone unless it says that it judges the tests too (1.11). A contract judges the modules of its root packages, tests among them where they stand inside a root, and no file outside the roots: neither universe of the rules page is that on a tree that holds both, and on this tree, whose test stands outside the roots, the source files are. What still waits on a page is the import of the contract itself: [`rules.md`](../rules.md) section 9 promises neither how a rule is declared nor a universe that a rule names as a set of files, such as the files of a contract's root packages. Its first layer holds the forbid on loads and with `direct = true`, and shows where the two readings part.

## Layer 1: the graph and its rules

The contexts may reach the payment library, the package `sdk/pay`, only through billing's gateway. `checkout.py` loads the library through the gateway and names it nowhere. `charge.py` names the library's client in the body of an `if TYPE_CHECKING:`, for types only (2.6 of [`graph.md`](../graph.md)). A test, `tests/test_checkout.py`, names the client directly, to replace it with a stand-in. The gateway and the test each load the package's `__init__.py` on the way to the client, by a parent package (2.7), and neither names it (2.13).

Each rule's subject is every file but the gateway and the library, the test among them:

- `only-the-gateway-loads-the-sdk` forbids them to reach a file of the library, up to `loaded`. It is broken by `checkout.py`, which reaches both of the library's files through the gateway; `charge.py`'s import for types only is not followed. It says nothing of tests, so it judges the source files alone (1.11 of [`rules.md`](../rules.md)), and the test, which reaches the library too, is no member.
- `only-the-gateway-names-the-sdk` is the same forbid with `direct = true`, and it is kept: no import statement of `checkout.py` names the library, and `charge.py` names it for types only, which `loaded` does not include (2.16 of [`graph.md`](../graph.md)). This is what the contract of the second layer says, and what import-linter keeps.
- `only-the-gateway-names-the-sdk-even-for-types` is that forbid up to `mentioned`, and `charge.py` breaks it, by its import for types only.
- `only-the-gateway-names-the-sdk-tests-included` is the forbid up to `loaded` judging the tests too, and the test breaks it, by the client that it names; it names no `__init__.py` of the library, which it loads on the way.

The selector of the dependents of the library, asked outside a rule, follows every edge: it names the test, which depends on it (1.7 of [`selector.md`](../selector.md)), and `charge.py`. The test's imports are `checkout.py` and the client alone (3.10).

Sketches:

- **Sketch, [`rules.md`](../rules.md) 9:** the import of a contract into a rule that keeps its meaning, by writing the contract's universe, the files of its root packages, into the rule as a universe that it names; and how `direct`, a point and the tests are spelled in a rule file. Here each rule is written in the pages' words.
- **Sketch, [`selector.md`](../selector.md) 5:** `except` with a pattern of paths; here each set is written out.
- **Sketch, [`graph.md`](../graph.md) 5:** how a file's text is read into its statements; here each edge is written out as 2.21 and 2.22 give it for the second layer's statements, `from sdk.pay import client` naming `sdk/pay/client.py` and loading `sdk/pay/__init__.py` on the way, with the hop word that the order of 2.6 gives where its statement stands, and less what the graph leaves out: the contexts' own `__init__.py` files and `sdk/__init__.py`, with the edges by a parent package to them, and the edge by a parent package, for types only, from `charge.py` to `sdk/pay/__init__.py`.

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
  ["contexts/billing/domain/charge.py", "sdk/pay/client.py", "for types only"],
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
when = "loaded"

[[rules]]
id = "only-the-gateway-names-the-sdk"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "tests/test_checkout.py"]
grain = "files"
to = ["sdk/pay/__init__.py", "sdk/pay/client.py"]
direct = true
when = "loaded"

[[rules]]
id = "only-the-gateway-names-the-sdk-even-for-types"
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
when = "loaded"
tests = true

# On loads, checkout reaches both files of the library; charge's import for types only is not followed, and the test is not judged.
[[judged]]
rule = "only-the-gateway-loads-the-sdk"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/__init__.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/__init__.py"], certainty = "certain" },
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/client.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"], certainty = "certain" },
]

# What checkout names is the gateway alone, and charge names the client for types only, as import-linter keeps the contract.
[[judged]]
rule = "only-the-gateway-names-the-sdk"
on = "tree"
verdict = "kept"
breaches = []

# Up to mentioned, charge's import for types only names the client.
[[judged]]
rule = "only-the-gateway-names-the-sdk-even-for-types"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/billing/domain/charge.py", reached = "sdk/pay/client.py", chain = ["contexts/billing/domain/charge.py", "sdk/pay/client.py"], certainty = "certain" },
]

# The test names the client, and loads the package's __init__.py by a parent package, never named.
[[judged]]
rule = "only-the-gateway-names-the-sdk-tests-included"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tests/test_checkout.py", reached = "sdk/pay/client.py", chain = ["tests/test_checkout.py", "sdk/pay/client.py"], certainty = "certain" },
]

# The test depends on the library, and the first three rules do not judge it; outside a rule, charge does too.
[[selected]]
on = "tree"
selector = { dependents = ["sdk/pay/__init__.py", "sdk/pay/client.py"] }
files = [
  "contexts/billing/domain/charge.py",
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

The contract file is import-linter's own form, and import-linter keeps it on this tree: `checkout.py` names no module of `sdk.pay`, its import of the library is indirect, `charge.py`'s import under `TYPE_CHECKING` is excluded, and `tests` is no root package, so the test is not judged. The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds two leaves, `describe` and `profile`, and neither is a command below.

```toml layer-2
waits_for = ["output.md 6.1", "graph.md 5", "rules.md 9", "selector.md 5"]

[tree]
".importlinter" = '''
[importlinter]
root_packages =
    contexts
    sdk
exclude_type_checking_imports = True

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
"contexts/billing/domain/charge.py" = "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    from sdk.pay import client\n\nTOTAL = 0\n"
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
line = "ordy check"
words = ["check"]
exit = 0
answer = "Sketch: the contract read in place, in a compatible reading, and kept, as import-linter keeps it."

[[commands]]
line = "ordy rules migrate"
words = ["rules", "migrate"]
exit = 0
answer = "Sketch: the rule file written from the contract: a forbid with `direct = true` up to `loaded`, and the universe that import-linter judged, so that the meaning is kept."
```
