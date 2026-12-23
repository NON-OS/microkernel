# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A screen as cells, each one character and one role ("text", "accent"...),
so that a page is drawn and tested without a terminal. theme.py gives each
role its colours. With ascii every glyph becomes one of ASCII."""

import unicodedata

ASCII = str.maketrans({"●": "x", "○": ".", "◆": "#", "◇": "o", "─": "-", "━": "=", "│": "|", "›": ">", "‹": "<",
                       "↑": "^", "↓": "v", "←": "<", "→": ">", "·": "-", "…": "~", "−": "-", "Ø": "O", "’": "'", "“": '"', "”": '"'})
# One letter a role, for the golden screens; a capital is the selected row.
LETTERS = {"text": ".", "dim": "d", "title": "t", "accent": "a", "rule": "r", "tab": "b", "key": "k", "danger": "w",
           "text+": "S", "dim+": "D", "title+": "T", "accent+": "A", "danger+": "W", "key+": "K"}


def clean(text, ascii_only=False):
    """`text` with every character one cell wide."""
    if ascii_only:
        text = text.translate(ASCII)
    out = []
    for ch in text:
        if ascii_only and not " " <= ch <= "~":
            ch = "?" if ch.isprintable() else " "
        elif not ch.isprintable():
            ch = " "
        elif unicodedata.east_asian_width(ch) in "WF" or unicodedata.combining(ch):
            ch = "?"
        out.append(ch)
    return "".join(out)


class Canvas:
    def __init__(self, width, height, ascii_only=False):
        self.w, self.h, self.ascii = width, height, ascii_only
        self.cells = [[(" ", "text")] * width for _ in range(height)]

    def put(self, y, x, text, role="text", width=None):
        """Write one line at (y, x), cut with an ellipsis to `width` cells or
        to the edge; the column after it."""
        room = self.w - x if width is None else min(width, self.w - x)
        if not 0 <= y < self.h or room <= 0:
            return x
        text = clean(text, self.ascii)
        if len(text) > room:
            text = text[:room - 1].rstrip() + ("~" if self.ascii else "…")
        for i, ch in enumerate(text):
            self.cells[y][x + i] = (ch, role)
        return x + len(text)

    def line(self, y, x, parts, width=None):
        """Write [(text, role)] one after the other; the column after them."""
        end = self.w if width is None else min(self.w, x + width)
        for text, role in parts:
            if x < end:
                x = self.put(y, x, text, role, end - x)
        return x

    def select(self, y, x, width):
        """Mark a stretch of a row as the one the keys act on."""
        if 0 <= y < self.h:
            for i in range(max(x, 0), min(x + width, self.w)):
                ch, role = self.cells[y][i]
                self.cells[y][i] = (ch, role.rstrip("+") + "+")

    def lines(self):
        return ["".join(ch for ch, _ in row).rstrip() for row in self.cells]

    def roles(self):
        """The roles of the cells, a letter each; a blank unselected cell is blank."""
        return ["".join(" " if ch == " " and not r.endswith("+") else LETTERS[r] for ch, r in row).rstrip()
                for row in self.cells]
