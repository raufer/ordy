# SPDX-License-Identifier: MIT OR Apache-2.0
"""Runs each drawn module of a tree on this interpreter, and prints each string that it marks.

The recorder, `examples/record/`, starts it once for each stub of the
tree, isolated (`-I -S -B`), in an empty folder, with the tree's folder as
its one argument, and writes the name of one module to a line of its
standard input. It imports each module, in the order given, with `mark`
among the builtins: `mark(key, value)` returns `value`, and where `value` is
a string, prints the module's name, the key and the value, with a tab
between them, as one line. A line of the module's name, a tab and one dot
ends the module's marks.

A module that does not import ends the whole recording, and so does a
string that holds a tab, a line end or a `$`, which the recorded file could
not hold: each with a line on standard error.
"""

import builtins
import importlib
import sys

UNWRITTEN = ("\t", "\n", "\r", "$")


def main():
    """Imports each module named on standard input, and prints its marks."""
    sys.path.insert(0, sys.argv[1])
    asked = [""]

    def mark(key, value):
        """Prints `value` under `key` where it is a string, and returns it."""
        if type(value) is str:
            if any(character in value for character in UNWRITTEN):
                sys.stderr.write(f"{asked[0]} marks {value!r} under {key}, which no line holds\n")
                raise SystemExit(1)
            sys.stdout.write(f"{asked[0]}\t{key}\t{value}\n")
        return value

    builtins.mark = mark
    for line in sys.stdin:
        name = line.rstrip("\n")
        asked[0] = name
        importlib.import_module(name)
        sys.stdout.write(f"{name}\t.\n")
    sys.stdout.flush()


if __name__ == "__main__":
    main()
