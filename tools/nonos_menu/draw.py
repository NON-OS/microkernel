# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The frame every page shares: the name and the pages on top, one line for
what was just said, one for the keys; and the small parts pages are made of."""

import textwrap

from .app import PAGES

LEAST = (72, 18)          # smaller than this, no page can be read
MARGIN = 2
ARROWS = {"↑↓": "up down", "←→": "left right", "↑ ↓": "up down", "← →": "left right"}
KEYS = (("Move", (("↑ ↓", "one row"), ("pgup pgdn", "one screen"), ("home end", "first and last row"),
                  ("tab, 1 to 7", "another page"))),
        ("Choose", (("space", "turn a component or a switch on or off"), ("← →", "change a value"),
                    ("enter", "open, take or start what the row says"), ("u U", "undo, as often as you like; bring it back"))),
        ("Find", (("/", "search every component, by name, service or what it does"),
                  ("f", "show all components, those on, those off, or those changed"), ("[ ]", "the group before or after; c closes the tests"))),
        ("Keep", (("s", "save to the file make image reads"), ("w", "write the choice under a name"),
                  ("q", "quit, asking first when something is not saved"), ("ctrl-z", "suspend; fg brings the menu back"))))


def wrap(text, width):
    return textwrap.wrap(text, max(width, 8), break_on_hyphens=False) or [""]


def named(names, width, lines=1):
    """The lines of as many names as fit, and how many more there are."""
    for n in range(len(names), 0, -1):
        said = wrap(", ".join(names[:n]) + (f" and {len(names) - n} more" if n < len(names) else ""), width)
        if len(said) <= lines and len(said[-1]) <= width:
            return said
    return [f"{len(names)} of them"]


def paragraph(cv, y, x, text, width, role="text", most=99):
    """Wrapped text; the row after it. More than `most` lines end in an ellipsis."""
    lines = wrap(text, width)
    if len(lines) > most:
        lines = lines[:most - 1] + [" ".join(lines[most - 1:])]
    for line in lines:
        cv.put(y, x, line, role, width)
        y += 1
    return y


def heading(cv, y, x, title, said="", width=None):
    end = cv.put(y, x, title, "title")
    if said:
        cv.put(y, end + 3, said, "dim", None if width is None else width - (end + 3 - x))
    return y + 2


def pairs(cv, y, x, rows, width, label=14):
    """[(name, value, role)] as two columns, the value wrapped; the row after."""
    for name, value, role in rows:
        cv.put(y, x, name, "dim", label - 1)
        y = paragraph(cv, y, x + label, value, width - label, role)
    return y


def scroll_mark(cv, y, right, top, room, count):
    """How much of a list is above and below what is shown, ending at `right`."""
    if count > room:
        parts = [f"↑ {top}"] if top else []
        parts += [f"↓ {count - room - top}"] if count - room - top > 0 else []
        said = "  ".join(parts)
        cv.put(y, right - len(said), said, "dim")


def state(app):
    """The word for how the choice and its file compare, and its role."""
    if app.problems:
        return "check file", "danger"
    if app.saved is None:
        return "unsaved", "accent"
    n = len(app.changes())
    return (f"{n} unsaved", "accent") if n else ("saved", "dim")


def top_bar(cv, app):
    x = cv.put(0, MARGIN, "NØNOS", "title")
    roomy = cv.w >= 132
    if cv.w >= 110 and app.version:
        cv.put(0, x + 1, app.version, "dim")
        x += 1 + len(app.version)
    word, role = state(app)
    cv.put(0, cv.w - MARGIN - len(word), word, role)
    cv.put(1, 0, "─" * cv.w, "rule")
    gap = 5 if roomy else 3 if cv.w >= 110 else 2
    x += 7 if roomy else 4 if cv.w >= 110 else 2
    for i, name in enumerate(PAGES):
        if roomy:
            x = cv.put(0, x, f"{i + 1} ", "dim")
        end = cv.put(0, x, name, "tab" if i == app.page else "dim")
        if i == app.page:
            cv.put(1, x, "━" * (end - x), "tab")
        x = end + gap


def bottom(cv, app, hints):
    y = cv.h - 1
    if app.asking:
        cv.line(y - 1, MARGIN, app.asking.parts(), cv.w - 2 * MARGIN)
        hints = app.asking.hints()
    elif app.message:
        cv.put(y - 1, MARGIN, app.message, "danger" if app.bad else "text", cv.w - 2 * MARGIN)
    hints = [(ARROWS.get(key, key) if cv.ascii else key, label) for key, label in hints]
    size = lambda some: sum(len(key) + len(label) + 4 for key, label in some)
    while len(hints) > 2 and size(hints) - 3 > cv.w - 2 * MARGIN:
        hints.pop(-3)                  # the last two say how to get help and how to leave
    x = MARGIN
    for key, label in hints:
        x = cv.line(y, x, [(key, "key"), (" " + label, "dim")]) + 3


def help_page(cv, app):
    y = heading(cv, 3, MARGIN, "Keys", "any key goes back")
    columns = 2 if cv.w >= 130 else 1
    width = (cv.w - 2 * MARGIN) // columns
    for i, (title, rows) in enumerate(KEYS):
        x = MARGIN + (i % columns) * width
        at = y if i % columns or i == 0 else y + 1
        if columns == 1:
            if i:
                y += 0 if cv.h < 30 else 1
            at = y
        for j, (key, what) in enumerate(rows):
            if not j:
                cv.put(at, x, title, "accent")
            cv.put(at + j, x + 10, ARROWS.get(key, key) if cv.ascii else key, "key", 12)
            cv.put(at + j, x + 23, what, "text", width - 25)
        if columns == 1 or i % columns:
            y = at + len(rows)
    if y < cv.h - 5:
        paragraph(cv, y + 1, MARGIN, "Nothing here needs the menu: tools/nonos-config --help lists the flag for every choice, "
                  "and make help every target.", min(cv.w - 2 * MARGIN, 96), "dim")


def screen(cv, app):
    """Draw everything: the frame, then the page in front."""
    from .pages import MODULES
    if cv.w < LEAST[0] or cv.h < LEAST[1]:
        for i, line in enumerate(("NØNOS", f"This window is {cv.w} by {cv.h}.", f"The menu needs {LEAST[0]} by {LEAST[1]}.",
                                  "Make it larger, or q.")):
            cv.put(i, 0, line, "title" if i == 0 else "text")
        return
    top_bar(cv, app)
    if app.help:
        help_page(cv, app)
        bottom(cv, app, [("any key", "goes back")])
        return
    page = MODULES[app.page]
    page.draw(cv, app)
    bottom(cv, app, page.hints(app))
