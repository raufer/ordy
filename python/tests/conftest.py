# SPDX-License-Identifier: MIT OR Apache-2.0
"""What the tests of every file share: the workspace's version, read from its one home."""

import tomllib
from pathlib import Path
from typing import Final

import pytest

MANIFEST: Final = Path(__file__).resolve().parents[2] / "Cargo.toml"
"""The workspace's manifest, two folders above this file's: the one home of the version."""


@pytest.fixture
def workspace_version() -> str:
    """Returns the version that the workspace's manifest states for the product."""
    with MANIFEST.open("rb") as manifest:
        return str(tomllib.load(manifest)["workspace"]["package"]["version"])
