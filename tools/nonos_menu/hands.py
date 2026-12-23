# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a key does, by what is in front of the person."""

from nonos_config.goals import GOALS

from . import acts, runs
from .ask import Prompt
from .facts import Row, problem, start
from .facts.index import GAP, RAIL
from .screens.frame import LIST, Grid


def press(app, key):
    """One key, by what is open: a question, the help, the search, then the page."""
    if isinstance(key, tuple) and key[0] == "paste":
        if app.query is not None and not app.asking:
            for one in key[1]:
                search(app, one)
        elif isinstance(app.asking, Prompt):
            app.asking.text += key[1]
    elif app.asking:
        app.asking.key(app, key)
    elif app.help:
        app.help = False
    elif isinstance(key, tuple):
        click(app, *key[1:])
    elif app.query is not None:
        search(app, key)
    elif not STAGES[app.stage](app, key):
        common(app, key)


def common(app, key):
    """The keys every page has."""
    low = key.lower() if len(key) == 1 else key
    if key in ("tab", "backtab"):
        app.open(RAIL[(app.rail + (1 if key == "tab" else -1)) % len(RAIL)][0])
    elif key == "/":
        app.stage, app.query = "page", ""
        app.at["find"] = 0
        app.say("")
    elif low == "b" and app.stage == "page":
        app.open("build")
        app.at[app.listing] = [r.key for r in app.page().rows].index("image")
    elif low == "u":
        app.undo()
    elif low == "r":
        app.redo()
    elif low == "s":
        app.save()
    elif low == "w":
        acts.save_as(app)
    elif key == "?":
        app.help = True
    elif low == "q":
        acts.quit_or_ask(app)


def first(app, key):
    answers = start.answers(app)
    if app.move("start", key, len(answers)):
        return True
    if key in ("enter", " "):
        name = answers[app.row("start", len(answers))][0]
        if name not in ("saved", "last"):
            app.title = name
            app.change(app.goal(next(g for g in GOALS if g.name == name)))
        app.open(RAIL[0][0])
        if name == "saved":
            app.open("saved")
        return True
    return key in ("tab", "esc")


def page(app, key):
    now = app.page()
    if key in ("esc", "backspace"):
        app.back()
        return True
    if now.text:
        step = {"up": -1, "k": -1, "down": 1, "j": 1, "pgup": -10, "pgdn": 10, "home": -10 ** 6, "end": 10 ** 6}.get(key)
        if step:
            app.top[app.name] = max(0, min(app.reading, app.top.get(app.name, 0) + step))
        elif key == " " and now.act:
            acts.space(app, Row(app.name, now.title, act=now.act))
        return bool(step) or key == " "
    if app.move(app.listing, key, len(now.rows)):
        return True
    if key in ("enter", " ") and now.rows:
        row = now.rows[app.row(app.listing, len(now.rows))]
        (acts.space if key == " " else acts.enter)(app, row)
        return True
    return False


def search(app, key):
    rows = app.page().rows
    if key in ("esc", "ctrl-c"):
        app.query = None
    elif key == "enter":
        if rows:
            path, r = app.found()[app.row("find", len(rows))]
            app.query = None
            app.rail, app.under = [n for n, _ in RAIL].index(path[0]), list(path[1:])
            app.at[app.name] = next((i for i, one in enumerate(app.page().rows) if one.key == r.key), 0)
            app.say("")
    elif key == "backspace":
        app.query, app.at["find"] = app.query[:-1], 0
    elif key == "ctrl-u":
        app.query = ""
    elif len(key) == 1:
        app.query, app.at["find"] = app.query + key, 0
    else:
        app.move("find", key, len(rows))


def trouble(app, key):
    fixes = problem.found(app)[0].fixes
    if key == "esc":
        app.stage = "page"
        app.say("")
    elif key in ("enter", " "):
        runs.fix(app, fixes[app.row("problem", len(fixes))][1])
    elif not app.move("problem", key, len(fixes)):
        if key not in ("u", "U"):
            return False
        app.undo()
        if not problem.found(app):
            app.stage = "page"
    return True


def building(app, key):
    running = app.build.status is None
    if key in ("l", "L"):
        app.stage, app.top["log"] = "log", 0
    elif running:
        if key in ("esc", "q", "Q"):
            app.asking = acts.Question("Stop the build?", [("y", "Stop it", lambda a: a.stop_build())])
    elif key in ("esc", "tab"):
        app.open("build")
    elif key == "enter":
        app.open("build")
        runs.run(app, "boot-image" if app.build.status == 0 else "image")
    elif key in ("w", "W") and app.build.status == 0:
        app.open("build")
        runs.run(app, "usb")
    return True


def log(app, key):
    step = {"up": 1, "k": 1, "down": -1, "j": -1, "pgup": 20, "pgdn": -20, "home": 10 ** 6, "end": -10 ** 6}.get(key)
    if step:
        app.top["log"] = max(0, min(app.reading, app.top.get("log", 0) + step))
    elif key in ("esc", "l", "L", "q", "enter"):
        app.stage = "building"
    return True


STAGES = {"start": first, "page": page, "problem": trouble, "building": building, "log": log}


def click(app, x, y):
    """The mouse: a click marks a row or opens a page of the rail; one on the
    marked row is Enter."""
    g = Grid(*app.size)
    if app.stage != "page" or app.query is not None and x < g.list - 2:
        return
    if x < g.list - 2:
        for i, (name, _) in enumerate(RAIL):
            if y == g.rail(i, i >= GAP):
                app.open(name)
    elif x < g.list + LIST + 2 and y >= g.first:
        rows, line = app.page().rows, (y - g.first) // g.step
        i = app.top.get(app.listing, 0) + line
        if line < g.rows and i < len(rows):
            if i == app.row(app.listing, len(rows)):
                press(app, "enter")
            else:
                app.at[app.listing] = i
                app.say("")
