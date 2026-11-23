# SPDX-License-Identifier: MIT OR Apache-2.0
"""The top of a package: what it gathers from the modules below it."""

from . import errors, models
from .errors import *
from .models import Model, Field as Column
from .. import shared
from ..shared.text import clean as _clean
import package.plugins, package.hooks as hooks

__all__ = ["Model", "Column"]
__all__ += errors.__all__
__all__.extend(["shared", "clean"])

clean = _clean
first, *rest = models.ALL


def __getattr__(name):
    if name == "legacy":
        try:
            from . import legacy
        except ImportError:
            legacy = None
        else:
            from .legacy import shim
        finally:
            import warnings

            warnings.warn("legacy")
        return legacy
    raise AttributeError(name)


class _Lazy:
    def __init__(self):
        self.loaded = {name: hooks.get(name) for name in rest}

    async def load(self):
        async with shared.lock:
            import asyncio

            await asyncio.sleep(0)


if __name__ == "__main__":
    import package.__main__
