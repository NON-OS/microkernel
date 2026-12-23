# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Where a choice starts: the full and the minimal set, the profiles of the
flake, and the choices written under a name in this checkout."""

import os

from nonos_config import file, store
from nonos_config.catalogue import GROUPS
from nonos_config.options import OPTIONS

from ..ask import Prompt
from ..draw import MARGIN, heading, pairs, paragraph, scroll_mark
from .carried import SHORT, carried

def rows(app):
    """[(name, about, whether it is a named choice)]"""
    return [(n, about, False) for n, about in app.cat.seeds()] + [(n, "written in this checkout", True) for n in app.names]


def components(app, name, named):
    """The components of a row, or None when its file cannot be read."""
    if not named:
        return app.cat.seed(name)
    try:
        return file.load(store.path_of(app.root, name), app.cat)[0].on
    except file.ConfigError:
        return None


def draw(cv, app):
    items = rows(app)
    at = app.row("profile", len(items))
    wide = cv.w >= 110
    y = heading(cv, 3, MARGIN, "Profile", "a starting point; every component can still be changed", cv.w - 2 * MARGIN)
    width = (cv.w * 11 // 20) if wide else cv.w - 2 * MARGIN
    tall = wide and cv.h >= 44
    room = min(len(items), cv.h // 2 - 3) if tall else cv.h - 3 - y if wide else cv.h - 10 - y
    top = app.window("profile", at, len(items), room)
    name_w = max(len(n) for n, _, _ in items) + 2
    for i, (name, about, named) in enumerate(items[top:top + room]):
        on = components(app, name, named)
        same = on == app.choice.on
        row = y + i
        cv.put(row, MARGIN + 1, "●" if same else " ", "accent")
        cv.put(row, MARGIN + 3, name, "text", name_w)
        cv.put(row, MARGIN + 3 + name_w, f"{len(on):>3}" if on is not None else "  ?", "text")
        cv.put(row, MARGIN + 8 + name_w, about, "dim", width - name_w - 9)
        if top + i == at:
            cv.select(row, MARGIN, width)
    scroll_mark(cv, y - 1, MARGIN + width, top, room, len(items))
    x, dy, dw = (MARGIN + width + 4, y, cv.w - width - 8) if wide else (MARGIN, cv.h - 9, cv.w - 2 * MARGIN)
    end = detail(cv, app, items[at], x, dy, dw, wide)
    if tall:
        name, _, named = items[at]
        carried(cv, app, f"What {name} carries", components(app, name, named) or frozenset(), max(y + room, end) + 1, cv.h - 3)


def detail(cv, app, item, x, y, width, wide):
    name, about, named = item
    on = components(app, name, named)
    if on is None:
        cv.put(y, x, name, "title")
        return paragraph(cv, y + 1, x, "Its file cannot be read.", width, "danger")
    more, less = len(on - app.choice.on), len(app.choice.on - on)
    end = cv.put(y, x, name, "title")
    said = f"turns {more} on and {less} off" if more or less else "is what you have"
    cv.put(y, end + 3, said, "accent", width - len(name) - 3)
    y += 1
    if wide:
        y = paragraph(cv, y, x, about[:1].upper() + about[1:] + ".", width, "dim") + 1
    for group, _ in GROUPS:
        mine = [s for s in app.cat.group(group) if s in on]
        total = len(app.cat.group(group))
        value = f"{len(mine)} of {total}"
        if group == "app" and mine and cv.h < 44:
            value += ": " + ", ".join(mine)
        if wide:
            y = pairs(cv, y, x, [(SHORT[group], value, "text")], width)
        else:
            cv.put(y, x, SHORT[group], "dim")
            cv.put(y, x + 14, value, "text", width - 14)
            y += 1
    if wide and not named:
        with_it, loader = app.cat.seed_with(name)
        labels = ", ".join(o.label for o in OPTIONS if o.feature in with_it)
        y = pairs(cv, y + 1, x, [("Loader", loader, "text"), ("Options", labels or "none", "text")], width)
        beside = app.cat.beside(name)
        if beside:
            y = pairs(cv, y, x, [("Not taken", ", ".join(beside), "danger")], width)
            y = paragraph(cv, y, x + 14, f"Only make dev-image PROFILE={name} builds it as it is.", width - 14, "dim")
    return y


def key(app, name):
    items = rows(app)
    if app.move("profile", name, len(items)):
        return True
    if name in ("enter", " "):
        word, _, named = items[app.row("profile", len(items))]
        if named:
            take(app, word)
        else:
            app.change(app.choice.but(on=app.cat.seed(word), **seeded(app, word)), f"started from {word}; u brings the choice before it back")
        return True
    return False


def seeded(app, word):
    """The options and the loader a profile brings beside its components."""
    with_it, loader = app.cat.seed_with(word)
    return {"options": with_it, "loader": loader}


def ask_name(app):
    app.asking = Prompt("Write this choice under the name:", write, hint="small letters, digits, - and _")


def take(app, word):
    try:
        choice, bad, stale = file.load(store.path_of(app.root, word), app.cat)
    except file.ConfigError as e:
        app.say(e.lines[0], bad=True)
        return
    app.change(choice)
    app.say(f"{word}: {(bad + stale)[0]}" if bad + stale else f"took {word}; u brings the choice before it back", bool(bad))


def write(app, word):
    if not store.NAME.match(word):
        app.say("a name has small letters, digits, - and _ alone; nothing written", bad=True)
        return
    path = store.path_of(app.root, word)
    if os.path.exists(path):
        app.say(f"{word} is there already; tools/nonos-config --keep --export {word} writes over it", bad=True)
        return
    app.save(path)


def hints(_app):
    return [("↑↓", "move"), ("enter", "start from it"), ("w", "write under a name"), ("tab", "next page"), ("s", "save"),
            ("u", "undo"), ("?", "keys"), ("q", "quit")]
