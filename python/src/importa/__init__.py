# SPDX-License-Identifier: MIT OR Apache-2.0
"""The Python package of importa."""

from typing import Final

from importa.native import agree, built
from importa.version import VERSION

# The package and its extension module are two halves of one build: a module
# built from another version is refused here, before anything reads it.
agree(built())

__version__: Final = VERSION
"""The package's version, under the name that tools look for."""

__all__ = ["__version__"]
