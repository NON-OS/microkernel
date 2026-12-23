# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A page with the rail: a title and rows, or a title and text; and beside a
list the panel on the component that is marked."""

from ..canvas import wrapped
from ..facts import parts
from ..facts.index import RAIL
from .frame import LIST, answer, footer, grid, head, rail, title

TONES = {"on": "on", "off": "mute", "plain": "soft", "weak": "weak"}
# What Space and Enter do, by the act of a row.
DOES = {"turn": [("Space", "On or off"), ("Enter", "Details")], "some": [("Space", "On or off")], "option": [("Space", "On or off")],
        "dev": [("Space", "On or off")], "pick": [("Enter", "Change")], "type": [("Enter", "Change")], "set": [("Enter", "Take it")],
        "run": [("Enter", "Start")], "load": [("Enter", "Open")], "open": [("Enter", "Open")], "do": [("Enter", "Do it")],
        "words": [("Enter", "Read")], "problem": [("Enter", "Show why")], "against": [("Enter", "Compare")]}


def draw(cv, app):
    g, page = grid(cv), app.page()
    cv.art = "teal"
    head(cv, app.title)
    rail(cv, None if app.query is not None else RAIL[app.rail][0])
    title(cv, g.list, g.title, page.title)
    if page.text:
        read(cv, app, g, page)
        return
    row = app.row(app.listing, len(page.rows)) if page.rows else 0
    top = app.window(app.listing, row, len(page.rows), g.rows)
    if not page.rows:
        for i, line in enumerate(wrapped(page.empty, LIST)):
            cv.put(g.list, g.first + i, line, "dim")
    for i, r in enumerate(page.rows[top:top + g.rows]):
        one(cv, g, g.first + i * g.step, r, top + i == row)
    now = page.rows[row] if page.rows else None
    if len(page.rows) > g.rows:
        shown = f"{top + 1} to {min(top + g.rows, len(page.rows))} of {len(page.rows)}"
        cv.right(g.list + LIST, g.title + (0 if g.small else 1), shown, "mute")
    if g.side and now and now.slug and app.query is None:
        panel(cv, g, parts.side(app, now.slug))
    answer(cv, app, g.list, LIST, now.about if now else "")
    footer(cv, app, keys(app, now), page.status, page.weak)


def keys(app, now):
    if app.query is not None:
        return [("↑↓", "Select"), ("Enter", "Go to it"), ("Esc", "Back")]
    out = [("↑↓", "Select")] + DOES.get(now.act[0] if now and now.act else "", [])
    out += [("Esc", "Back")] if app.under else [("Tab", "Next")]
    out += [("B", "Build")] if app.name != "build" else []
    return out + [("/", "Find"), ("?", "Help")]


def one(cv, g, y, r, marked):
    if marked:
        cv.tone("band", g.list - 2, y, LIST + 4, min(g.step, 2))
    if not g.small:
        cv.rule(g.list, y - 1, LIST)
    cv.put(g.list, y, r.name, "paper" if marked else "soft", marked, g.list + LIST - len(r.value) - 2 * bool(r.value))
    if r.value:
        cv.right(g.list + LIST, y, r.value, "soft" if marked and r.tone == "off" else TONES[r.tone], marked)
    if not g.small and r.about:
        cv.put(g.list, y + 1, r.about, "dim" if marked else "mute", False, g.list + LIST)


def panel(cv, g, side):
    """The panel: what one component may do, needs and cannot do."""
    x, y, width = g.side, g.first - 1, 21
    lines = [(line, "paper", True) for line in wrapped(side.title, width)]
    for heading, some in side.parts:
        lines += [("", "dim", False), (heading, "dim", False)]
        for text, weak in some:
            lines += [(line, "weak" if weak else "soft", False) for line in wrapped(text, width)]
    lines = lines[:g.keys - 4 - y]
    cv.tone("panel", x - 2, y - 1, width + 4, len(lines) + 2)
    for i, (text, role, bold) in enumerate(lines):
        cv.put(x, y + i, text, role, bold, x + width)


def read(cv, app, g, page):
    """A page of text; what has no room is reached with the arrow keys."""
    lines = []
    for i, (text, role) in enumerate(page.text):
        heads = role in ("dim", "paper")
        if i and heads:
            lines.append(("", role))
        lines += [(line, role) for line in wrapped(text, LIST)]
    room = g.keys - 1 - g.first
    most = max(0, len(lines) - room)
    app.reading = most
    top = app.top[app.name] = max(0, min(app.top.get(app.name, 0), most))
    for i, (text, role) in enumerate(lines[top:top + room]):
        cv.put(g.list, g.first + i, text, role, role == "paper")
    more = f"{most - top} more line{'s' * (most - top != 1)}" if most > top else ""
    footer(cv, app, [("↑↓", "Read on")] * bool(most) + DOES.get(page.act[0] if page.act else "", [])[:1] + [("Esc", "Back")], more or page.status, page.weak)
