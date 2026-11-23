# SPDX-License-Identifier: MIT OR Apache-2.0
"""The settings of an application, read by its version of Python."""

import sys
import typing as t
from pathlib import Path

__lazy_modules__ = ["yaml", "app.heavy"]

import yaml
import app.heavy
from app.heavy import Model as Heavy

if sys.version_info >= (3, 11):
    from enum import StrEnum
elif sys.platform == "win32":
    from .compat import StrEnum
else:
    StrEnum = str

if t.TYPE_CHECKING:
    from .models import User, Group as Team

ROOT = Path(__file__).parent
FILES = [ROOT / name for name in ("base.yaml", "local.yaml")]
type Loader = t.Callable[[Path], dict]


class Level(StrEnum):
    LOW = "low"
    HIGH = "high"

    import logging

    log = logging.getLogger(__name__)


def read(path: Path, loader: Loader = yaml.safe_load) -> "User":
    match path.suffix:
        case ".yaml":
            return loader(path)
        case _:
            import configparser

            return configparser.ConfigParser()


__lazy_modules__.remove("app.heavy")
while not FILES:
    from .defaults import FILES
else:
    del t
