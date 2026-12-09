# U12: a small library, one package, a person at a terminal

**For** the one maintainer of a small library of one package, at a terminal. **They want** the package's layers said in the fewest lines, `cli` over `service` over `core`, and an answer they can read.

## Layer 1: layers as modules

Each layer is one module of the package `tally`. A layer may load those below it and never those above, so two forbids: `core` reaches neither `service` nor `cli`, and `service` does not reach `cli`. The package's `__init__.py` imports `cli`, to give its command at the top, and `core` imports a name from the package itself, which loads `__init__.py` first. So `core` reaches both layers above it, and `service` reaches `cli`, by the package's `__init__.py`, which every import of a module of `tally` loads on the way (2.22 of [`graph.md`](../graph.md)): three breaches, each proved by its chain. `core` also imports `tally/output.py`, a helper that is no layer and that loads `cli`'s console: so each chain from `core` to `cli` has two routes of one length, through `__init__.py` and through `output.py`, and the chain is the one whose path comes first at the first place where they differ, `tally/__init__.py` (3.5 and 3.6 of [`graph.md`](../graph.md)).

`service` also names a type, for type checkers only, from `tally/compat.py`, a module that the library no longer has: an import that would fail where a type checker reads it, and that a run of the library never runs. The maintainer wants each such name caught, by the default rule, written here as a declared forbid: no source file writes a missing name (1.16 of [`selector.md`](../selector.md)), each by one statement, `direct = true`, up to `mentioned`, so that a name for types only counts (1.37 of [`rules.md`](../rules.md)). `service` breaks it with `tally.compat.Alias`, the name that its statement looks up, proved by that statement.

- **Sketch, [`rules.md`](../rules.md) 9:** `layers` as the smallest configuration, a table of `pyproject.toml`, with each layer a module.

```toml layer-1
[graphs.tree]
files = ["tally/__init__.py", "tally/cli.py", "tally/core.py", "tally/output.py", "tally/service.py"]
roots = ["."]
written = [
  { in = "tally/__init__.py", from = "tally.cli", names = ["main"] },
  { in = "tally/cli.py", from = "tally", names = ["service"] },
  { in = "tally/core.py", from = "tally", names = ["__version__", "output"] },
  { in = "tally/output.py", from = "tally.cli", names = ["console"] },
  { in = "tally/service.py", from = "tally", names = ["core"] },
  { in = "tally/service.py", from = "tally.compat", names = ["Alias"], stands = "for types only" },
]
missing = [["tally/service.py", "tally.compat.Alias", "for types only"]]

[[rules]]
id = "layers/core-loads-nothing-above"
form = "forbid"
subject = ["tally/core.py"]
grain = "files"
to = ["tally/cli.py", "tally/service.py"]

[[rules]]
id = "layers/service-loads-no-cli"
form = "forbid"
subject = ["tally/service.py"]
grain = "files"
to = ["tally/cli.py"]

[[rules]]
id = "names/each-name-a-module"
form = "forbid"
subject = "kind:source"
grain = "files"
to = "missing:"
direct = true
when = "mentioned"

[[judged]]
rule = "layers/core-loads-nothing-above"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tally/core.py", reached = "tally/cli.py", chain = ["tally/core.py", "tally/__init__.py", "tally/cli.py"], certainty = "certain" },
  { member = "tally/core.py", reached = "tally/service.py", chain = ["tally/core.py", "tally/__init__.py", "tally/cli.py", "tally/service.py"], certainty = "certain" },
]

[[judged]]
rule = "layers/service-loads-no-cli"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tally/service.py", reached = "tally/cli.py", chain = ["tally/service.py", "tally/__init__.py", "tally/cli.py"], certainty = "certain" },
]

[[judged]]
rule = "names/each-name-a-module"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tally/service.py", reached = "missing:tally.compat.Alias", chain = ["tally/service.py", "tally.compat.Alias"], certainty = "certain" },
]
```

## Layer 2: the terminal

`--human` is an option of every command (5.1 of [`output.md`](../output.md)). The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each answer below, and each command below but `ordy why`, which section 1 of [`questions.md`](../questions.md) states; no other leaf of the output page's tree is a command below.
- **Sketch, [`output.md`](../output.md) 9:** the exit status of a check whose result holds a new breach of a rule in `hold` mode (3.1 of [`record.md`](../record.md)). Its line is a result: `ok` is true, since the command ran, and its findings are in the result, each with its state. Whether such a result exits `0` is what the output page does not promise, and here it is written as `4`.
- **Sketch, [`output.md`](../output.md) 7.5:** the rendering for a person, which is not covered.

```toml layer-2
waits_for = ["output.md 6.1", "output.md 9", "output.md 7.5", "rules.md 9"]

[tree]
"pyproject.toml" = '''
[project]
name = "tally"
version = "0.3.0"

[[tool.ordy.units]]
match = "tally"
layers = ["cli", "service", "core"]
'''
"tally/__init__.py" = "from tally.cli import main\n"
"tally/cli.py" = "from tally import service\n"
"tally/service.py" = "from typing import TYPE_CHECKING\n\nfrom tally import core\n\nif TYPE_CHECKING:\n    from tally.compat import Alias\n"
"tally/core.py" = "from tally import __version__\nfrom tally import output\n"
"tally/output.py" = "from tally.cli import console\n"

[[commands]]
line = "ordy check --human"
words = ["check", "--human"]
exit = 4
answer = "Sketch: three breaches rendered for a person, each with its chain through `tally/__init__.py`, and the fix: import the version from a module that imports nothing."

[[commands]]
line = "ordy why tally/core.py --to tally/cli.py --human"
words = ["why", "tally/core.py", "--to", "tally/cli.py", "--human"]
exit = 0
answer = "Sketch: the chain `tally/core.py`, `tally/__init__.py`, `tally/cli.py`, rendered."
```
