# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.version`."""

import re
from importlib import metadata

import pytest

import ordy
from ordy.native import built
from ordy.version import VERSION, numbers, spelled


def test_the_package_states_the_workspace_s_version(workspace_version: str) -> None:
    """The package and its extension module state one version, the workspace's.

    Scenario: the version is read from its one home, the workspace's manifest,
    which spells it as Cargo does; then from the module that holds the
    package's, from the package's own `__version__`, and from the extension
    module, which was built from the workspace.

    Expected behavior:
    - the package's version is the one that the manifest states, as Python's
      index spells it;
    - the package's `__version__` is that same version;
    - the extension module was built from the version that the manifest
      states, in Cargo's spelling.
    """
    assert spelled(workspace_version) == VERSION
    assert ordy.__version__ == spelled(workspace_version)
    assert built() == workspace_version


def test_a_version_gives_its_three_numbers(workspace_version: str) -> None:
    """A version gives its major, minor and patch numbers.

    Scenario: the numbers are asked of `12.0.345`, and of no version at all,
    beside the three numbers that the workspace's manifest states.

    Expected behavior:
    - `12.0.345` gives 12, 0 and 345;
    - with no version given, the numbers are those of the workspace's version.
    """
    release = workspace_version.partition("-")[0]
    major, minor, patch = (int(part) for part in release.split("."))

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
    ("cargo", "python"),
    [
        ("0.1.0", "0.1.0"),
        ("0.1.0-alpha.1", "0.1.0a1"),
        ("0.2.3-beta.12", "0.2.3b12"),
        ("10.0.0-rc.3", "10.0.0rc3"),
    ],
)
def test_a_version_in_cargo_s_spelling_is_spelt_as_python_s_index_spells_it(
    cargo: str, python: str
) -> None:
    """A version as Cargo spells it is spelt as Python's index spells it.

    Scenario: a release, an alpha, a beta and a release candidate, each as
    Cargo spells it, are spelt for Python's index.

    Expected behavior:
    - the release is spelt as it is;
    - the alpha, the beta and the release candidate are spelt with `a`, `b` and
      `rc` and their number after the three numbers, with no `-` and no `.`.
    """
    assert spelled(cargo) == python


@pytest.mark.parametrize(
    "version", ["0.2.0a1", "0.2.0-dev.1", "0.2.0-alpha", "0.2.0-alpha.01", "9.9.9 ", ""]
)
def test_a_text_that_is_no_pre_release_of_cargo_s_is_spelt_as_it_is(version: str) -> None:
    """A text that is no pre-release in Cargo's spelling is returned as it is.

    Scenario: an alpha already in Python's spelling, a pre-release whose mark
    Python does not use, an alpha with no number, an alpha whose number opens
    with a zero, a version with a space after it, and an empty text are spelt
    for Python's index.

    Expected behavior:
    - each is returned as it was given.
    """
    assert spelled(version) == version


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
        "00.2.0",
        "0.02.0",
        "0.2.00",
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
    space, and of a part whose digit is not an ASCII digit; of a first, a
    second and a third part that opens with a zero and is not zero; then of a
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

    Scenario: the metadata of the distribution `ordy-api` is read, as the
    wheel that holds the package installed it.

    Expected behavior:
    - the distribution's version is the package's;
    - it requires one distribution, the program's, `ordy`, at exactly that version.
    """
    assert metadata.version("ordy-api") == VERSION
    assert metadata.requires("ordy-api") == [f"ordy=={VERSION}"]
