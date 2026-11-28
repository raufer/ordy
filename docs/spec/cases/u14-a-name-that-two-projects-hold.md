# U14: one name in two projects, a repository of small services

**For** the maintainers of a repository of small services, each a project of its own with its own `helpers` package. **They want** each service read with its own `helpers` and no other's, and a script that belongs to no service shown for what it is: one that may load either.

## Layer 1: each file's own project first

Three projects, each rooted at its own folder: `orders` and `payments` each hold a regular package `helpers`, and `tools` holds a script. A file tries its own project's roots first (2.36 of [`graph.md`](../graph.md)), and a regular package closes its name where it is found (2.20 there). So `orders/app.py` names its own `helpers.audit`, for certain, and no edge goes from it to the package of `payments`. And `payments/app.py`, which writes the same statement, names nothing of `orders`: its own `helpers` holds no `audit`, and that is a missing import, as it is for Python, which never consults a second package (2.39 and 2.27 there).

`tools/report.py` is of a project that holds no `helpers`. Two projects hold one, and nothing written says which a run's path puts first: the statement is read once in each, and every edge so read is possible. In `orders` it names `audit.py`, with the `__init__.py` on the way; in `payments`, where the name is held no further, it names that `__init__.py`. It writes no missing import, since one of the two holds the name (2.39 there). So the forbid on the script is possibly broken, and the forbid between the two services is kept.

```toml layer-1
[graphs.tree]
files = [
  "orders/app.py",
  "orders/helpers/__init__.py",
  "orders/helpers/audit.py",
  "payments/app.py",
  "payments/helpers/__init__.py",
  "tools/report.py",
]
projects = [
  { folder = "orders", roots = ["orders"] },
  { folder = "payments", roots = ["payments"] },
  { folder = "tools", roots = ["tools"] },
]
written = [
  { in = "orders/app.py", import = "helpers.audit" },
  { in = "payments/app.py", import = "helpers.audit" },
  { in = "tools/report.py", import = "helpers.audit" },
]
missing = [["payments/app.py", "helpers.audit", "at import"]]

[[rules]]
id = "services/payments-loads-no-orders"
form = "forbid"
subject = ["payments/app.py"]
grain = "files"
to = ["orders/helpers/__init__.py", "orders/helpers/audit.py"]

[[rules]]
id = "tools/loads-no-service"
form = "forbid"
subject = ["tools/report.py"]
grain = "files"
to = ["orders/helpers/audit.py", "payments/helpers/__init__.py"]

[[judged]]
rule = "services/payments-loads-no-orders"
on = "tree"
verdict = "kept"
breaches = []

[[judged]]
rule = "tools/loads-no-service"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "tools/report.py", reached = "orders/helpers/audit.py", chain = ["tools/report.py", "orders/helpers/audit.py"], certainty = "possible" },
  { member = "tools/report.py", reached = "payments/helpers/__init__.py", chain = ["tools/report.py", "payments/helpers/__init__.py"], certainty = "possible" },
]
```

## Layer 2: the terminal

The answers are sketches:

- **Sketch, [`rules.md`](../rules.md) 9:** the two forbids as tables of a rule file at the repository's top.
- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since the output page's tree holds two leaves, `describe` and `profile`, and neither is a command below.
- **Sketch, [`output.md`](../output.md) 9:** the exit status of a check whose result holds no new breach, here written as `0`.

```toml layer-2
waits_for = ["rules.md 9", "output.md 6.1", "output.md 9"]

[tree]
"ordy.toml" = '''
[[forbid]]
id = "services/payments-loads-no-orders"
from = "payments/app.py"
to = "orders/helpers"

[[forbid]]
id = "tools/loads-no-service"
from = "tools/report.py"
to = "orders/helpers/audit.py | payments/helpers/__init__.py"
'''
"orders/pyproject.toml" = "[project]\nname = \"orders\"\nversion = \"1.0.0\"\n"
"orders/app.py" = "import helpers.audit\n"
"orders/helpers/__init__.py" = ""
"orders/helpers/audit.py" = ""
"payments/pyproject.toml" = "[project]\nname = \"payments\"\nversion = \"1.0.0\"\n"
"payments/app.py" = "import helpers.audit\n"
"payments/helpers/__init__.py" = ""
"tools/pyproject.toml" = "[project]\nname = \"tools\"\nversion = \"1.0.0\"\n"
"tools/report.py" = "import helpers.audit\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 0
answer = "Sketch: a result with no certain breach: `services/payments-loads-no-orders` kept, and `tools/loads-no-service` possibly broken, by a possible breach to each of the two packages."

[[commands]]
line = "ordy why tools/report.py --to orders/helpers/audit.py"
words = ["why", "tools/report.py", "--to", "orders/helpers/audit.py"]
exit = 0
answer = "Sketch: the chain `tools/report.py`, `orders/helpers/audit.py`, its one edge possible, read in the project `orders`."
```
