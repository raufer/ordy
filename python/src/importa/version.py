# SPDX-License-Identifier: MIT OR Apache-2.0
"""The package's version, and its three numbers."""

from typing import Final

VERSION: Final = "0.1.0"
"""The version of the package, which is the version of the workspace."""


def numbers(version: str = VERSION) -> tuple[int, int, int]:
    """Returns the major, minor and patch numbers of `version`.

    Raises:
        ValueError: `version` is not three whole numbers joined by dots.

    """
    match version.split("."):
        case [major, minor, patch] if all(
            part.isascii() and part.isdigit() for part in (major, minor, patch)
        ):
            return (int(major), int(minor), int(patch))
        case _:
            message = f"`{version}` is not a version of three whole numbers, such as `0.1.0`."
            raise ValueError(message)
