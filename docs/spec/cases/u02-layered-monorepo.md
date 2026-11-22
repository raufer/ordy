# U2: a layered monorepo, said once

**For** the architect of a monorepo of contexts, each with its layers, and of one adapter per vendor. **They want** the structure said once: a domain that loads no HTTP client, a door to each vendor, vendors that are peers, and a context map in levels.

The door is this case's one claim that waits on a page: a door is two rules, a grant and a constraint that reaches the vendor only through the door, and [`rules.md`](../rules.md) section 9 does not promise doors, grants or a set that a route must avoid. Everything else is a forbid that the pages state.

## Layer 1: the graph and its rules

Two contexts, `billing` and `orders`, two vendors, `post` and `pay`, and the shop's HTTP client, `clients/http.py`. `billing`'s domain is `invoice.py` and `rates.py`. `rates.py` may load the client: a dotted name handed to a loader at run time, so the edge is possible, not certain.

- `billing/domain-loads-no-client` forbids the domain's files to reach the client. Its strict reading, on the possible graph, finds a breach for each of the two files, and its lenient reading, on the certain graph, finds none: the rule is possibly broken (5.2 of [`rules.md`](../rules.md)), and each breach is possible.
- `vendors-are-peers` forbids each vendor, a member at the grain of units, to reach the files of every other vendor, `siblings(self)` ([`selector.md`](../selector.md) 4.2). `pay` imports `post`: one breach, certain.
- `context-map/billing-loads-no-orders` says the context map's levels: `orders` stands above `billing`, so `orders` may load `billing`, and `billing` never loads `orders`. It is kept.

Sketches:

- **Sketch (D07, D19):** `when = "loaded"` on the first rule, so that a client named for types only does not count. [`graph.md`](../graph.md) 2.6 states no `when`.
- **Sketch (D19):** `ext:` for the client as an external package, `unit:` with a pattern for the vendors and the contexts, and a template's paths relative to its unit. [`selector.md`](../selector.md) section 5: "An atom other than a path and a unit, such as a tag, a package that the codebase does not hold, a kind of file, or what a change touches", and "A path that names a directory, and a pattern that names several paths", are not promised. Here the client is a file of the codebase, and each set is written out.
- **Sketch (D32a):** `levels` as a key of a rule file that writes the context map once, and `reads` and `publishes`: [`rules.md`](../rules.md) section 9, "How a rule is declared".
- **Sketch (D33):** the door from `billing` to `post`, `contexts/billing/infrastructure/mail.py`, as a grant to name `post`'s words and a constraint that every other file of `billing` reaches `post` only through it, `avoiding=` the door ([`rules.md`](../rules.md) section 9; [`selector.md`](../selector.md) section 5, "a set that a route must avoid").

```toml layer-1
[graphs.tree]
files = [
  "clients/http.py",
  "contexts/billing/application/send.py",
  "contexts/billing/domain/invoice.py",
  "contexts/billing/domain/rates.py",
  "contexts/billing/infrastructure/mail.py",
  "contexts/orders/application/place.py",
  "contexts/orders/domain/order.py",
  "vendors/pay/api.py",
  "vendors/post/api.py",
]
certain = [
  ["contexts/billing/application/send.py", "contexts/billing/domain/invoice.py"],
  ["contexts/billing/application/send.py", "contexts/billing/infrastructure/mail.py"],
  ["contexts/billing/domain/invoice.py", "contexts/billing/domain/rates.py"],
  ["contexts/billing/infrastructure/mail.py", "vendors/post/api.py"],
  ["contexts/orders/application/place.py", "contexts/billing/application/send.py"],
  ["contexts/orders/application/place.py", "contexts/orders/domain/order.py"],
  ["vendors/pay/api.py", "vendors/post/api.py"],
]
possible = [
  ["contexts/billing/domain/rates.py", "clients/http.py"],
]

[graphs.tree.units]
billing = ["contexts/billing/application/send.py", "contexts/billing/domain/invoice.py", "contexts/billing/domain/rates.py", "contexts/billing/infrastructure/mail.py"]
orders = ["contexts/orders/application/place.py", "contexts/orders/domain/order.py"]
pay = ["vendors/pay/api.py"]
post = ["vendors/post/api.py"]

[[rules]]
id = "billing/domain-loads-no-client"
form = "forbid"
subject = ["contexts/billing/domain/invoice.py", "contexts/billing/domain/rates.py"]
grain = "files"
to = ["clients/http.py"]

[[rules]]
id = "vendors-are-peers"
form = "forbid"
subject = { union = [{ unit = "pay" }, { unit = "post" }] }
grain = "units"
to = "siblings(self)"

[[rules]]
id = "context-map/billing-loads-no-orders"
form = "forbid"
subject = { unit = "billing" }
grain = "units"
to = { unit = "orders" }

[[judged]]
rule = "billing/domain-loads-no-client"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "contexts/billing/domain/invoice.py", reached = "clients/http.py", chain = ["contexts/billing/domain/invoice.py", "contexts/billing/domain/rates.py", "clients/http.py"], certainty = "possible" },
  { member = "contexts/billing/domain/rates.py", reached = "clients/http.py", chain = ["contexts/billing/domain/rates.py", "clients/http.py"], certainty = "possible" },
]

[[judged]]
rule = "vendors-are-peers"
on = "tree"
verdict = "broken"
breaches = [
  { member = "pay", reached = "vendors/post/api.py", chain = ["vendors/pay/api.py", "vendors/post/api.py"], certainty = "certain" },
]

[[judged]]
rule = "context-map/billing-loads-no-orders"
on = "tree"
verdict = "kept"
breaches = []
```

## Layer 2: the structure said once, and asked

The rule file below is a sketch of D32a's keys, from the design's own sketch. The answers are sketches.

```toml layer-2
delivery = "D32a"

[tree]
"importa.toml" = '''
[templates.context]
layers = ["api", "application", "infrastructure", "domain"]
publishes = ["application", "domain"]

[[templates.context.forbid]]
id = "domain-loads-no-client"
from = "domain"
to = "//clients/http.py"
when = "loaded"
why = "A domain states its rules in its own words."
fix = "Ask through a port in application/, or move the call to infrastructure/."

[[units]]
match = "contexts/*"
template = "context"
levels = [["orders"], ["billing"]]

[[units]]
match = "vendors/*"
open = true

[[forbid]]
id = "vendors-are-peers"
from = "unit:vendors/*"
to = "siblings(self)"
'''
"contexts/billing/importa.toml" = '''
[[doors]]
foreign = "//vendors/post"
at = "infrastructure/mail.py"
'''
"contexts/billing/domain/invoice.py" = "from contexts.billing.domain import rates\n"
"contexts/billing/domain/rates.py" = "import importlib\nclient = importlib.import_module(CLIENT)\n"
"vendors/pay/api.py" = "from vendors.post import api\n"

[[commands]]
line = "importa check"
words = ["check"]
exit = 4
answer = "Sketch: a refusal of the code `refused` for the new breach of `vendors-are-peers`, and `billing/domain-loads-no-client` possibly broken, by two possible breaches."

[[commands]]
line = "importa why contexts/billing/domain/invoice.py --to clients/http.py"
words = ["why", "contexts/billing/domain/invoice.py", "--to", "clients/http.py"]
exit = 0
answer = "Sketch: the chain `invoice.py`, `rates.py`, `clients/http.py`, its last edge possible."

[[commands]]
line = "importa scope contexts/billing/domain/invoice.py"
words = ["scope", "contexts/billing/domain/invoice.py"]
exit = 0
answer = "Sketch: the rules that govern the file, what it may name, and the door through which `billing` reaches `post`."

[[commands]]
line = "importa explain billing/domain-loads-no-client"
words = ["explain", "billing/domain-loads-no-client"]
exit = 0
answer = "Sketch: the rule, its why and its fix."
```
