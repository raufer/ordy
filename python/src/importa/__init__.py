# SPDX-License-Identifier: MIT OR Apache-2.0
"""The Python package of importa."""

from typing import Final

from importa.version import VERSION

__version__: Final = VERSION
"""The package's version, under the name that tools look for."""

__all__ = ["__version__"]
