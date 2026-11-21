# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `importa.version`."""

import re
import tomllib
from importlib import metadata
from pathlib import Path
from typing import Final

import pytest

import importa
from importa.native import built
from importa.version import VERSION, numbers

MANIFEST: Final = Path(__file__).resolve().parents[2] / "Cargo.toml"
"""The workspace's manifest, two folders above this file's: the one home of the version."""


def stated() -> str:
    """Returns the version that the workspace's manifest states for the product."""
    with MANIFEST.open("rb") as manifest:
        return str(tomllib.load(manifest)["workspace"]["package"]["version"])


def test_the_package_states_the_workspace_s_version() -> None:
    """The package and its extension module state one version, the workspace's.

    Scenario: the version is read from its one home, the workspace's manifest;
    then from the module that holds the package's, from the package's own
    `__version__`, and from the extension module, which was built from the
    workspace.

    Expected behavior:
    - the package's version is the one that the manifest states;
    - the package's `__version__` is that same version;
    - the extension module was built from that same version.
    """
    version = stated()

    assert version == VERSION
    assert importa.__version__ == version
    assert built() == version


def test_a_version_gives_its_three_numbers() -> None:
    """A version gives its major, minor and patch numbers.

    Scenario: the numbers are asked of `12.0.345`, and of no version at all,
    beside the three numbers that the workspace's manifest states.

    Expected behavior:
    - `12.0.345` gives 12, 0 and 345;
    - with no version given, the numbers are those of the workspace's version.
    """
    major, minor, patch = (int(part) for part in stated().split("."))

    assert numbers("12.0.345") == (12, 0, 345)
    assert numbers() == (major, minor, patch)


@pytest.mark.parametrize("version", ["0.2.0a1", "0.2.0b12", "0.2.0rc3"])
def test_a_pre_release_in_python_s_spelling_gives_the_numbers_of_its_release(version: str) -> None:
    """A pre-release, as Python spells one, gives the three numbers of its release.

    Scenario: the numbers are asked of an alpha, of a beta and of a release
    candidate of `0.2.0`, each in Python's own spelling.

    Expected behavior:
    - each gives 0, 2 and 0.
    """
    assert numbers(version) == (0, 2, 0)


@pytest.mark.parametrize(
    "version",
    [
        "",
        "1.2",
        "1.2.3.4",
        "1.x.3",
        "1.2.-3",
        "1. 2.3",
        "1.\uff12.3",
        "0.2.0rc",
        "0.2.0c1",
        "0.2.0rc1.1",
        "0.2.0-rc.1",
    ],
)
def test_a_version_that_is_not_three_whole_numbers_is_refused(version: str) -> None:
    """A text that is not three whole numbers joined by dots is refused.

    Scenario: the numbers are asked of an empty text, of two parts, of four
    parts, of a part that is a letter, of a negative part, of a part with a
    space, and of a part whose digit is not an ASCII digit; then of a
    pre-release with no number, of one with a mark that Python does not use, of
    one with a part after it, and of one in Cargo's spelling.

    Expected behavior:
    - each raises `ValueError`, whose message names the text and shows a
      version that reads.
    """
    message = f"`{version}` is not a version of three whole numbers, such as `0.1.0`."
    with pytest.raises(ValueError, match=f"^{re.escape(message)}$"):
        numbers(version)


def test_the_distribution_states_the_package_s_version_and_requires_the_program_at_it() -> None:
    """The installed distribution states the package's version, and requires the program at it.

    Scenario: the metadata of the distribution `importa-api` is read, as the
    wheel that holds the package installed it.

    Expected behavior:
    - the distribution's version is the package's;
    - it requires one distribution, the program's, at exactly that version.
    """
    assert metadata.version("importa-api") == VERSION
    assert metadata.requires("importa-api") == [f"importa=={VERSION}"]
