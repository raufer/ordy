# U4: one import connects many pairs

**For** the author of a pull request whose one added import lets a whole unit reach another, and for the reviewer who reads its result. **They want** to see the import they added, and how many breaches it caused, before the pairs it connected.

This case's central claim waits on a page: the **cause** of a new breach, and the grouping of breaches by it, are not stated: [`rules.md`](../rules.md) section 9 does not promise "The cause of a new breach, a cut, and an item of work". Its first layer holds every breach, each with its chain and its state, from which the cause follows.

## Layer 1: the graph and its rule

`web` has five pages and a hub, which every page imports; `store` has four files, reached from `store/db.py`. The head adds two imports: `web/hub.py` imports `store/db.py`, and `web/page1.py` imports `store/cache.py`. So each of the six files of `web` now reaches each of the four of `store`: 24 pairs, each a new breach of `web-loads-no-store` (2.1 of [`rules.md`](../rules.md)), each proved by its chain (3.6 of [`graph.md`](../graph.md)). The base holds none.

Read as a sketch, the cause of each is the first import on its chain that the change added. Read from the chains below: the chain of `web/page1.py` to `store/cache.py` is the one added import `web/page1.py` to `store/cache.py`, and each of the 23 other chains passes `web/hub.py` to `store/db.py`. So the counts by cause are 23 and 1, and they add up to the 24 breaches.

- **Sketch, [`rules.md`](../rules.md) 9:** the cause, the grouping of new breaches under the first such import on each chain, and a finding that leads with that import and its count.

A second rule, `pages-load-no-store`, judges the pages alone at the grain of units: its subject's set holds the five pages and not the hub, so its one member, `web`, holds the pages alone (1.3 of [`rules.md`](../rules.md)), and its chain to `store/db.py` starts at a page, never at the hub. It is broken by four new breaches, one for each file of `store`, each proved by the shortest chain from a page, of the routes of one length the one whose path comes first (3.5 and 3.6 of [`graph.md`](../graph.md)).

```toml layer-1
[graphs.base]
files = [
  "store/cache.py", "store/db.py", "store/rows.py", "store/schema.py",
  "web/hub.py", "web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py",
]
certain = [
  ["store/db.py", "store/cache.py"],
  ["store/db.py", "store/rows.py"],
  ["store/db.py", "store/schema.py"],
  ["web/page1.py", "web/hub.py"],
  ["web/page2.py", "web/hub.py"],
  ["web/page3.py", "web/hub.py"],
  ["web/page4.py", "web/hub.py"],
  ["web/page5.py", "web/hub.py"],
]

[graphs.base.units]
store = ["store/cache.py", "store/db.py", "store/rows.py", "store/schema.py"]
web = ["web/hub.py", "web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py"]

[graphs.head]
files = [
  "store/cache.py", "store/db.py", "store/rows.py", "store/schema.py",
  "web/hub.py", "web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py",
]
certain = [
  ["store/db.py", "store/cache.py"],
  ["store/db.py", "store/rows.py"],
  ["store/db.py", "store/schema.py"],
  ["web/hub.py", "store/db.py"],
  ["web/page1.py", "store/cache.py"],
  ["web/page1.py", "web/hub.py"],
  ["web/page2.py", "web/hub.py"],
  ["web/page3.py", "web/hub.py"],
  ["web/page4.py", "web/hub.py"],
  ["web/page5.py", "web/hub.py"],
]

[graphs.head.units]
store = ["store/cache.py", "store/db.py", "store/rows.py", "store/schema.py"]
web = ["web/hub.py", "web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py"]

[[rules]]
id = "web-loads-no-store"
form = "forbid"
subject = { unit = "web" }
grain = "files"
to = { unit = "store" }

[[rules]]
id = "pages-load-no-store"
form = "forbid"
subject = ["web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py"]
grain = "units"
to = { unit = "store" }

[[judged]]
rule = "web-loads-no-store"
on = "base"
verdict = "kept"
breaches = []

[[judged]]
rule = "pages-load-no-store"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { member = "web", reached = "store/cache.py", chain = ["web/page1.py", "store/cache.py"], certainty = "certain", state = "new" },
  { member = "web", reached = "store/db.py", chain = ["web/page1.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new" },
  { member = "web", reached = "store/rows.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new" },
  { member = "web", reached = "store/schema.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new" },
]

[[judged]]
rule = "web-loads-no-store"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { member = "web/hub.py", reached = "store/cache.py", chain = ["web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new" },
  { member = "web/hub.py", reached = "store/db.py", chain = ["web/hub.py", "store/db.py"], certainty = "certain", state = "new" },
  { member = "web/hub.py", reached = "store/rows.py", chain = ["web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new" },
  { member = "web/hub.py", reached = "store/schema.py", chain = ["web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new" },
  { member = "web/page1.py", reached = "store/cache.py", chain = ["web/page1.py", "store/cache.py"], certainty = "certain", state = "new" },
  { member = "web/page1.py", reached = "store/db.py", chain = ["web/page1.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new" },
  { member = "web/page1.py", reached = "store/rows.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new" },
  { member = "web/page1.py", reached = "store/schema.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new" },
  { member = "web/page2.py", reached = "store/cache.py", chain = ["web/page2.py", "web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new" },
  { member = "web/page2.py", reached = "store/db.py", chain = ["web/page2.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new" },
  { member = "web/page2.py", reached = "store/rows.py", chain = ["web/page2.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new" },
  { member = "web/page2.py", reached = "store/schema.py", chain = ["web/page2.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new" },
  { member = "web/page3.py", reached = "store/cache.py", chain = ["web/page3.py", "web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new" },
  { member = "web/page3.py", reached = "store/db.py", chain = ["web/page3.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new" },
  { member = "web/page3.py", reached = "store/rows.py", chain = ["web/page3.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new" },
  { member = "web/page3.py", reached = "store/schema.py", chain = ["web/page3.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new" },
  { member = "web/page4.py", reached = "store/cache.py", chain = ["web/page4.py", "web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new" },
  { member = "web/page4.py", reached = "store/db.py", chain = ["web/page4.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new" },
  { member = "web/page4.py", reached = "store/rows.py", chain = ["web/page4.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new" },
  { member = "web/page4.py", reached = "store/schema.py", chain = ["web/page4.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new" },
  { member = "web/page5.py", reached = "store/cache.py", chain = ["web/page5.py", "web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new" },
  { member = "web/page5.py", reached = "store/db.py", chain = ["web/page5.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new" },
  { member = "web/page5.py", reached = "store/rows.py", chain = ["web/page5.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new" },
  { member = "web/page5.py", reached = "store/schema.py", chain = ["web/page5.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new" },
]
```

## Layer 2: the one line the author reads

The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each answer below, and each command below but `ordy why`, which section 1 of [`questions.md`](../questions.md) states; no other leaf of the output page's tree is a command below.
- **Sketch, [`output.md`](../output.md) 9:** the exit status of a check whose result holds a new breach of a rule in `hold` mode (3.1 of [`record.md`](../record.md)). Its line is a result: `ok` is true, since the command ran, and its findings are in the result, each with its state. Whether such a result exits `0` is what the output page does not promise, and here it is written as `4`.

```toml layer-2
waits_for = ["output.md 6.1", "output.md 9", "rules.md 9"]

[tree]
"ordy.toml" = '''
[[forbid]]
id = "web-loads-no-store"
from = "web"
to = "store"
'''
"web/hub.py" = "from store import db\n"
"web/page1.py" = "from web import hub\nfrom store import cache\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "Sketch: a result whose new breaches are grouped under two causes: `web/hub.py` importing `store.db`, the cause of 23 new breaches, and `web/page1.py` importing `store.cache`, the cause of 1; each finding's chain in the record."

[[commands]]
line = "ordy why web/page3.py --to store/rows.py"
words = ["why", "web/page3.py", "--to", "store/rows.py"]
exit = 0
answer = "Sketch: the chain `web/page3.py`, `web/hub.py`, `store/db.py`, `store/rows.py`, its second edge added by this change."
```
