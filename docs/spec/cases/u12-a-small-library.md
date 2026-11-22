# U12: a small library, one package, a person at a terminal

**For** the one maintainer of a small library of one package, at a terminal. **They want** the package's layers said in the fewest lines, `cli` over `service` over `core`, and an answer they can read.

## Layer 1: layers as modules

Each layer is one module of the package `tally`. A layer may load those below it and never those above, so two forbids: `core` reaches neither `service` nor `cli`, and `service` does not reach `cli`. The package's `__init__.py` imports `cli`, to give its command at the top, and `core` imports a name from the package itself, which loads `__init__.py` first. So `core` reaches both layers above it, and `service` reaches `cli`, through `core`: three breaches, each proved by its chain.

- **Sketch (D14, D15):** that importing a name from `tally` loads `tally/__init__.py`, an edge to the parent package. [`graph.md`](../graph.md) 1.4: "This version states no rule that finds a file's module from its path, or the file that an import statement loads". Here the edge is written out.
- **Sketch (D32a, D57):** `layers` as the smallest configuration, a table of `pyproject.toml`, with each layer a module.

```toml layer-1
[graphs.tree]
files = ["tally/__init__.py", "tally/cli.py", "tally/core.py", "tally/service.py"]
certain = [
  ["tally/__init__.py", "tally/cli.py"],
  ["tally/cli.py", "tally/service.py"],
  ["tally/core.py", "tally/__init__.py"],
  ["tally/service.py", "tally/core.py"],
]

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
  { member = "tally/service.py", reached = "tally/cli.py", chain = ["tally/service.py", "tally/core.py", "tally/__init__.py", "tally/cli.py"], certainty = "certain" },
]
```

## Layer 2: the terminal

`--human` is an option of every command (5.1 of [`output.md`](../output.md)), and the rendering for a person is not promised. The answers are sketches.

```toml layer-2
delivery = "D55"

[tree]
"pyproject.toml" = '''
[project]
name = "tally"
version = "0.3.0"

[[tool.importa.units]]
match = "tally"
layers = ["cli", "service", "core"]
'''
"tally/__init__.py" = "from tally.cli import main\n"
"tally/cli.py" = "from tally import service\n"
"tally/service.py" = "from tally import core\n"
"tally/core.py" = "from tally import __version__\n"

[[commands]]
line = "importa check --human"
words = ["check", "--human"]
exit = 4
answer = "Sketch: three breaches rendered for a person, each with its chain through `tally/__init__.py`, and the fix: import the version from a module that imports nothing."

[[commands]]
line = "importa why tally/core.py --to tally/cli.py --human"
words = ["why", "tally/core.py", "--to", "tally/cli.py", "--human"]
exit = 0
answer = "Sketch: the chain `tally/core.py`, `tally/__init__.py`, `tally/cli.py`, rendered."
```
