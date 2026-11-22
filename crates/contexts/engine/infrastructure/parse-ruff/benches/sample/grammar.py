# SPDX-License-Identifier: MIT OR Apache-2.0
"""A module in the grammar of Python 3.15, with one form of each version since 3.8.

It is read, and never run: the tests of `importa-parse-ruff` read it under the
grammars of 3.15 and of 3.14, and its benchmark reads it as a tree of one file.
"""

from __future__ import annotations

lazy import json
lazy from collections import OrderedDict

import os
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

# Python 3.12: a type alias and a generic function, by their own statements.
type Pairs[K, V] = list[tuple[K, V]]


def first[T](items: list[T]) -> T | None:
    return items[0] if items else None


# Python 3.8: an assignment expression.
if (count := len(os.sep)) > 0:
    pass


# Python 3.10: a match statement.
def kind(value: object) -> str:
    match value:
        case {"name": str(name)}:
            return name
        case [first_item, *_]:
            return repr(first_item)
        case _:
            return "other"


# Python 3.11: except*, and Python 3.14: exception types with no parentheses.
def guarded() -> None:
    try:
        pass
    except* ValueError:
        pass
    try:
        pass
    except KeyError, IndexError:
        pass


# Python 3.12: an f-string that reuses its own quote; Python 3.14: a t-string.
def greeting(names: list[str]) -> str:
    joined = f"{", ".join(names)}"
    template = t"hello {joined}"
    return str(template)


async def stream(items: Iterator[int]) -> list[int]:
    return [item async for item in aiter_of(items)]


async def aiter_of(items: Iterator[int]):
    for item in items:
        yield item


def encoded() -> str:
    return json.dumps(OrderedDict(count=count))
