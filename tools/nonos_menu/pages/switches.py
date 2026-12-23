# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Rows of values to choose from, as the Machine and the Security page show
them: every value on the row, the one taken marked."""

from dataclasses import dataclass

from ..ask import Prompt
from ..draw import MARGIN, paragraph


@dataclass(frozen=True)
class Row:
    field: str
    label: str
    values: tuple           # (value, the word for it); empty for a number that is typed
    about: tuple            # paragraphs
    least: int = 0
    most: int = 0
    danger: str = ""        # what to know before taking it


def taken(app, row):
    if row.values == ALWAYS:
        return True
    if row.field.startswith("dev:"):
        return row.field[4:] in app.choice.dev
    value = getattr(app.choice, row.field)
    return value


ONOFF = ((True, "on"), (False, "off"))
ALWAYS = ((True, "always on"),)


def give(app, row, value):
    c = app.choice
    if row.field.startswith("dev:"):
        name = row.field[4:]
        app.change(c.but(dev=c.dev | {name} if value else c.dev - {name}))
    else:
        app.change(c.but(**{row.field: value}))


def draw(cv, app, name, rows, y, width, label):
    """The rows; the row after them."""
    at, line = app.row(name, len(rows)), y
    for i, row in enumerate(rows):
        cv.put(line, MARGIN + 1, row.label, "text")
        now, x = taken(app, row), MARGIN + label
        if not row.values:
            cv.put(line, x, f"{now}", "accent")
            cv.put(line, x + len(str(now)) + 3, "enter types another", "dim")
        values = list(row.values)
        if values and now not in [v for v, _ in values]:
            values.append((now, str(now)))
        gap = 3 if cv.w >= 110 else 1
        for value, word in values:
            is_on = value == now
            role = ("danger" if row.danger and value else "accent") if is_on else "dim"
            x = cv.put(line, x, ("● " if is_on else "○ ") + word, role) + gap
        if i == at:
            cv.select(line, MARGIN, width)
        line += 1
        if spelled(cv):
            line = about(cv, row, line, MARGIN + label, width - label - 2) + 1
        elif cv.h >= 30:
            line += 1
    return line


def spelled(cv):
    """Whether there is room to explain every row, not only the one in front."""
    return cv.w >= 110 and cv.h >= 40


def columns(cv, y):
    """(width of the left column, where the right one starts, its first row)"""
    if cv.w < 110:
        return cv.w - 2 * MARGIN, MARGIN + 1, y
    width = (cv.w - 2 * MARGIN) * 3 // 5 if spelled(cv) else (cv.w - 2 * MARGIN - 4) // 2
    return width, MARGIN + width + 4, y


def about(cv, row, y, x, width):
    for text in row.about:
        y = paragraph(cv, y, x, text, width, "dim" if spelled(cv) else "text")
    return paragraph(cv, y, x, row.danger, width, "danger") if row.danger else y


def key(app, name, rows, pressed):
    if app.move(name, pressed, len(rows)):
        return True
    row = rows[app.row(name, len(rows))]
    if row.values == ALWAYS and pressed in ("left", "right", " ", "enter"):
        app.say(f"{row.label} is always on: no build leaves it out")
        return True
    if pressed in ("left", "right", "h", "l", " ") and row.values:
        values = [v for v, _ in row.values]
        now = taken(app, row)
        i = values.index(now) if now in values else 0
        step = -1 if pressed in ("left", "h") else 1
        i = (i + step) % len(values) if pressed == " " or row.values == ONOFF else max(0, min(i + step, len(values) - 1))
        give(app, row, values[i])
        return True
    if row.most and (pressed == "enter" or pressed in tuple("0123456789") and not row.values):
        typed(app, row, "" if pressed == "enter" else pressed)
        return True
    if pressed == "enter" and row.values:
        return key(app, name, rows, " ")
    return False


def typed(app, row, text=""):
    def then(app, said):
        if said == "" and row.values:
            give(app, row, "")
        elif said.isascii() and said.isdigit() and row.least <= int(said) <= row.most:
            give(app, row, str(int(said)))
        else:
            app.say(f"{row.label}: a number from {row.least} to {row.most}; nothing changed", bad=True)
    app.asking = Prompt(row.label + ":", then, text, f"{row.least} to {row.most}" + (", or nothing for the default" if row.values else ""))
