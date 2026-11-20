# SPDX-License-Identifier: MIT OR Apache-2.0
"""The extension module, as the package reads it: the version it was built from."""

# The one import of the extension module. Its binary is built into the wheel
# and is never in the tree, where its stub, `_native.pyi`, stands for it.
from importa import _native  # pyright: ignore[reportMissingModuleSource]
from importa.version import VERSION


def built() -> str:
    """Returns the version of the workspace that the extension module was built from."""
    return _native.version()


def agree(module: str, package: str = VERSION) -> None:
    """Holds the version that the extension module was built from to the package's.

    Raises:
        ImportError: the extension module was built from another version.

    """
    if module != package:
        message = (
            f"The extension module was built from version `{module}`, and the package is "
            f"version `{package}`. Install the two from one build."
        )
        raise ImportError(message)
