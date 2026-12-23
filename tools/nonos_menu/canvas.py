# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A screen as cells: each one character, the role of its colour and whether
it is bold. A page is drawn and tested without a terminal; theme.py gives the
roles their colours, paint.py puts the picture behind them."""

import unicodedata
from dataclasses import dataclass, field

ASCII = str.maketrans({"─": "-", "█": "#", "░": ".", "■": "*", "↑": "^", "↓": "v", "←": "<", "→": ">", "Ø": "O", "’": "'"})
LETTERS = {"paper": "p", "soft": "s", "dim": "d", "mute": "m", "on": "O", "weak": "W", "line": "-", "track": "t"}


def clean(text, ascii_only=False):
    """`text` with every character one cell wide."""
    out = []
    for ch in text.translate(ASCII) if ascii_only else text:
        if ascii_only and not " " <= ch <= "~":
            ch = "?" if ch.isprintable() else " "
        elif not ch.isprintable():
            ch = " "
        elif unicodedata.east_asian_width(ch) in "WF" or unicodedata.combining(ch):
            ch = "?"
        out.append(ch)
    return "".join(out)


def wrapped(text, width):
    """The lines of `text`, broken between words; a word longer than a line is
    broken after a / . , - or _ of it, for a path or a list of names."""
    out, line = [], ""
    for word in text.split():
        while len(word) > width:
            room = width - len(line) - bool(line)
            cut = max((word.rfind(c, 0, max(room, 0)) for c in "/.,-_")) + 1
            if cut <= 0 and line:
                out.append(line)
                line = ""
                continue
            cut = cut if cut > 0 else width
            out.append((line + " " if line else "") + word[:cut])
            line, word = "", word[cut:]
        if line and len(line) + 1 + len(word) > width:
            out.append(line)
            line = word
        else:
            line = f"{line} {word}".strip()
    return out + ([line] if line else [])


@dataclass
class Title:
    x: int
    y: int
    text: str
    role: str
    size: int       # 60 on a page, 46 for a question


@dataclass
class Canvas:
    w: int
    h: int
    ascii: bool = False
    art: str = ""               # the picture behind the page
    tones: list = field(default_factory=list)       # [(kind, x, y, w, h)]
    titles: list = field(default_factory=list)
    faults: list = field(default_factory=list)      # what a test looks for: cut, over or under another text

    def __post_init__(self):
        self.cells = [[(" ", "paper", False)] * self.w for _ in range(self.h)]

    def put(self, x, y, text, role="soft", bold=False, end=None):
        """Write one line; the column after it. Text past `end` is cut, and
        that is a fault of the page."""
        text = clean(str(text), self.ascii)
        end = self.w if end is None else min(end, self.w)
        if not 0 <= y < self.h or x + len(text) > end:
            self.faults.append(f"cut at {x},{y}: {text}")
        for i, ch in enumerate(text[:max(0, end - x)] if 0 <= y < self.h else ""):
            if self.cells[y][x + i][0] != " " and ch != " ":
                self.faults.append(f"over another text at {x + i},{y}: {text}")
            self.cells[y][x + i] = (ch, role, bold)
        return x + len(text)

    def right(self, x, y, text, role="soft", bold=False):
        """Write `text` so that it ends before column x; where it starts."""
        start = x - len(clean(str(text), self.ascii))
        self.put(max(start, 0), y, text, role, bold, x)
        return start

    def rule(self, x, y, w):
        self.put(x, y, "─" * w, "line")

    def tone(self, kind, x, y, w, h):
        self.tones.append((kind, x, y, w, h))

    def title(self, x, y, text, role="paper", size=60):
        """A title three rows high, its cells on the middle one where the
        terminal shows no pictures."""
        self.titles.append(Title(x, y, text, role, size))

    def blank(self, x, y, w, h):
        for row in self.cells[y:y + h]:
            for i in range(x, min(x + w, self.w)):
                row[i] = (" ", "paper", False)

    def flat(self):
        """The cells with the titles written as text."""
        for t in self.titles:
            self.put(t.x, t.y + 1, t.text, t.role, True)
        self.titles = []
        return self

    def toned(self, x, y):
        """The tones at a cell, the first drawn first."""
        return [k for k, tx, ty, w, h in self.tones if tx <= x < tx + w and ty <= y < ty + h]

    def lines(self):
        return ["".join(c[0] for c in row).rstrip() for row in self.cells]

    def roles(self):
        """A letter for each cell: its role, B for the band, P for the panel."""
        out = []
        for y, row in enumerate(self.cells):
            line = ""
            for x, (ch, role, _) in enumerate(row):
                on = self.toned(x, y)
                line += LETTERS[role] if ch != " " else {"band": "B", "panel": "P"}.get(on[-1], " ") if on else " "
            out.append(line.rstrip())
        return out
