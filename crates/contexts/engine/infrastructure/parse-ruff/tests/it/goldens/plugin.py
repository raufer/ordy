# SPDX-License-Identifier: MIT OR Apache-2.0
"""A loader of plugins: what a small library's module looks like."""

from __future__ import annotations

import importlib.metadata as metadata
import os.path
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

lazy import json
lazy from collections import OrderedDict

if TYPE_CHECKING:
    from collections.abc import Iterator

    from .registry import Registry
else:
    Registry = object

try:
    import tomllib
except ImportError:
    import tomli as tomllib

__all__ = ["Plugin", "load"]

GROUP = os.path.basename(__file__)
ORDER = OrderedDict()


@dataclass
class Plugin:
    name: str
    options: dict[str, object] = field(default_factory=dict)

    def dump(self) -> str:
        return json.dumps({"name": self.name})

    def entry(self):
        from . import entries

        return entries.find(f"{__name__}.{self.name}")


def load(registry: Registry) -> Iterator[Plugin]:
    for found in metadata.entry_points(group=GROUP):
        with open(found.name, "rb") as stream:
            import pickle

            yield Plugin(found.name, tomllib.load(stream) or pickle.load(stream))
