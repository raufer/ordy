# SPDX-License-Identifier: MIT OR Apache-2.0
"""The package's version, and its three numbers."""

import re
from typing import Final

VERSION: Final = "0.1.0"
"""The version of the package, which is the version of the workspace."""

NUMBER: Final = "(0|[1-9][0-9]*)"
"""A whole number in its one spelling: no zero opens it, unless it is zero."""

FORM: Final = re.compile(rf"{NUMBER}\.{NUMBER}\.{NUMBER}(?:(?:a|b|rc)[0-9]+)?")
"""Three whole numbers joined by dots, and after them a pre-release as Python spells one."""


def numbers(version: str = VERSION) -> tuple[int, int, int]:
    """Returns the major, minor and patch numbers of `version`.

    A pre-release reads too, in Python's own spelling: `0.2.0a1`, `0.2.0b1` and
    `0.2.0rc1` each give the numbers of `0.2.0`. A number has one spelling, as
    the workspace's manifest writes it: `00.2.0` is no version.

    Raises:
        ValueError: `version` is not three whole numbers joined by dots, with or
            without a pre-release after them.

    """
    found = FORM.fullmatch(version)
    if found is None:
        message = f"`{version}` is not a version of three whole numbers, such as `0.1.0`."
        raise ValueError(message)
    return (int(found.group(1)), int(found.group(2)), int(found.group(3)))
