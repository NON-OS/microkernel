# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The one grid every page is drawn on: where the margin, the rail, the list
and the panel are at each size of the terminal, and what every page has, the
name, the rail, the keys and the line that answers."""

from ..canvas import wrapped
from ..facts.index import GAP, RAIL

LEAST = (80, 24)
LIST = 62               # the width of a list, at every size


class Grid:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.small = w < 100 or h < 30          # one line a row, a thin margin
        self.margin = 3 if self.small else 7
        self.list = 15 if self.small else 26    # the column of titles and rows
        self.title = 2 if self.small else 4
        self.first = 4 if self.small else 9     # the line of the first row
        self.step = 1 if self.small else 3      # the lines of a row with its rule
        self.keys = h - 2 if self.small else h - 3
        self.said = self.keys - 2               # where an answer or a sentence stands
        self.side = 93 if w >= 118 and not self.small else 0
        self.rows = (self.keys - 3 - self.first) // self.step if self.small else (h - 16) // 3 + 1

    def rail(self, i, past):
        """The line of entry `i` of the rail; those `past` the gap stand one lower."""
        return 2 + i + past if self.small else 6 + 2 * i + past

    @property
    def right(self):
        return self.w - self.margin


def grid(cv):
    return Grid(cv.w, cv.h)


def too_small(cv):
    """A terminal of less than 80 by 24 gets one sentence."""
    if cv.w >= LEAST[0] and cv.h >= LEAST[1]:
        return False
    for i, line in enumerate(wrapped(f"Make the window larger. The menu needs {LEAST[0]} by {LEAST[1]}, this is {cv.w} by {cv.h}.", max(cv.w - 2, 20))):
        if i < cv.h and len(line) <= cv.w:
            cv.put(0, i, line, "paper")
    return True


def head(cv, name=""):
    g = grid(cv)
    y = 0 if g.small else 2
    cv.put(g.margin, y, "NØNOS", "paper", True)
    if name:
        cv.right(g.right, y, name, "dim")


def rail(cv, on):
    g = grid(cv)
    for i, (key, name) in enumerate(RAIL):
        cv.put(g.margin, g.rail(i, i >= GAP), name, "on" if key == on else "dim", key == on)


def title(cv, x, y, text, role="paper", size=60):
    """A title; one line high on a small screen."""
    if grid(cv).small:
        cv.put(x, y, text, role, True)
    else:
        cv.title(x, y, text, role, size)


def footer(cv, app, keys, status="", weak=False):
    """The keys on one line and, at its right end, how things are; or what is
    asked, or what the last key did. Where there is no room for all the keys,
    those before the last are left to the help page."""
    g = grid(cv)
    if app.asking:
        app.asking.draw(cv, g.margin, g.keys, g.right)
        return
    said = "" if g.small else app.message
    room = g.right - (len(status) + 3 if status else 0)
    if len(said) > room - g.margin:
        status, room = "", g.right
    if status:
        cv.right(g.right, g.keys, status, "weak" if weak else "dim")
    if said:
        cv.put(g.margin, g.keys, wrapped(said, room - g.margin)[0], "weak" if app.bad else "soft")
        return
    x = g.margin
    wide = [len(key) + 1 + len(text) + 3 for key, text in keys]
    while len(wide) > 2 and x + sum(wide) - 3 > room:       # the first and the last stay longest
        del wide[-2]
        keys = keys[:len(wide) - 1] + keys[-1:]
    for key, text in keys:
        x = cv.put(x, g.keys, key, "paper", True)
        x = cv.put(x + 1, g.keys, text, "dim") + 3


def answer(cv, app, x, width, otherwise=""):
    """On a small screen what the last key did, or the sentence of the row, on
    the lines above the keys; a large one has room for both at their places."""
    g = grid(cv)
    if not g.small:
        return
    text = app.message or otherwise
    lines = wrapped(text, width)
    if len(lines) > 2:
        lines = [lines[0], lines[1][:width - 1].rsplit(" ", 1)[0] + "…"]
    y = g.keys - 1 - len(lines)
    for i, line in enumerate(lines[:2]):
        cv.put(x, y + i, line, "weak" if app.message and app.bad else "soft" if app.message else "dim")
