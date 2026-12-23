# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What each page of the menu says, as plain data: a page is a title and rows,
a row a name, a value and one short sentence. Nothing here draws; screens/
does, and a test reads the same rows."""

from dataclasses import dataclass, field


@dataclass(frozen=True)
class Row:
    key: str
    name: str
    value: str = ""
    about: str = ""
    tone: str = "plain"         # of the value: on, off, plain or weak
    act: tuple = ()             # what the keys do: ("turn", slug), ("some", slugs), ("step", field), ("type", field),
    #                             ("option", feature), ("dev", name), ("open", page), ("run", target), ("do", name),
    #                             ("pick", field), ("set", field, value), ("load", name), ("words", title, line...)
    more: str = ""              # what help says of it
    slug: str = ""              # the component it is about


@dataclass
class Page:
    title: str
    rows: list = field(default_factory=list)
    status: str = ""            # the right end of the last line
    weak: bool = False          # whether the status is a warning
    empty: str = ""             # what a page with no rows says
    text: list = field(default_factory=list)        # a page to read instead of rows: [(paragraph, role)]
    act: tuple = ()             # what Space does on a page to read, as the act of a Row


@dataclass
class Side:
    """What the panel beside a list says of one component."""
    title: str
    parts: list = field(default_factory=list)       # [(heading, [(line, whether it is a warning)])]
