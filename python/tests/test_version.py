# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `importa.version`."""

import re
from importlib import metadata

import pytest

import importa
from importa.native import built
from importa.version import VERSION, numbers


def test_the_package_states_the_workspace_s_version() -> None:
    """The package and its extension module state one version, the workspace's.

    Scenario: the version is read from the module that holds it, from the
    package's own `__version__`, and from the extension module, which was
    built from the workspace.

    Expected behavior:
    - the version is `0.1.0`;
    - the package's `__version__` is that same version;
    - the extension module was built from that same version.
    """
    assert VERSION == "0.1.0"
    assert importa.__version__ == "0.1.0"
    assert built() == "0.1.0"


def test_a_version_gives_its_three_numbers() -> None:
    """A version gives its major, minor and patch numbers.

    Scenario: the numbers are asked of `12.0.345`, and of no version at all.

    Expected behavior:
    - `12.0.345` gives 12, 0 and 345;
    - with no version given, the package's own gives 0, 1 and 0.
    """
    assert numbers("12.0.345") == (12, 0, 345)
    assert numbers() == (0, 1, 0)


@pytest.mark.parametrize(
    "version", ["", "1.2", "1.2.3.4", "1.x.3", "1.2.-3", "1. 2.3", "1.\uff12.3"]
)
def test_a_version_that_is_not_three_whole_numbers_is_refused(version: str) -> None:
    """A text that is not three whole numbers joined by dots is refused.

    Scenario: the numbers are asked of an empty text, of two parts, of four
    parts, of a part that is a letter, of a negative part, of a part with a
    space, and of a part whose digit is not an ASCII digit.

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
