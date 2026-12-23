# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The screens that are no list: the first question, what would not work, the
build while it runs, its log, and the help."""

from ..canvas import wrapped
from ..facts import problem, start
from ..facts.steps import clock
from .frame import LIST, answer, footer, grid, head, rail, title

BAR = 47


def first(cv, app):
    """What are you building?"""
    g, answers = grid(cv), start.answers(app)
    cv.art = "mark-62"
    head(cv)
    title(cv, g.margin, g.title + (0 if g.small else 1), "What are you building?", size=46)
    y, row, x = 5 if g.small else 10, app.row("start", len(answers)), g.margin
    saved = next(i for i, a in enumerate(answers) if a[0] in ("last", "saved"))
    for i, (key, name, lines) in enumerate(answers):
        if i == saved:
            y += 1
        if i != row:
            cv.put(x, y, name, "soft" if key not in ("last", "saved") else "dim")
            y += 1 if g.small else 2
            continue
        cv.put(x, y, "/", "on", True)
        cv.put(x + 3, y, name, "paper", True)
        text = [part for line in lines for part in wrapped(line, 44)]
        for line in text:
            y += 1
            cv.put(x + 3, y, line, "dim")
        y += 2
    if app.message:
        answer(cv, app, g.margin, 74)
    status, weak = start.ready(app)
    footer(cv, app, [("↑↓", "Select"), ("Enter", "Continue"), ("Q", "Leave")], status, weak)


def trouble(cv, app):
    g, some = grid(cv), problem.found(app)
    p, x = some[0], g.list
    cv.art = "teal"
    head(cv, app.title)
    rail(cv, "try" if app.trouble == "start" else "build")
    title(cv, x, g.title, p.title, "weak")
    y = g.first
    for text, role in ((p.lead, "soft"), (p.why, "dim")):
        for line in wrapped(text, LIST):
            cv.put(x, y, line, role)
            y += 1
    y += 1
    for text in p.names:
        for line in wrapped(text, LIST)[:4]:
            cv.put(x, y, line, "soft")
            y += 1
    y += 1
    row = app.row("problem", len(p.fixes))
    for i, (words, _) in enumerate(p.fixes):
        high = 1 if g.small else 3
        middle = y + high // 2
        if i == row:
            cv.tone("band", x - 2, y, LIST + 4, high)
            cv.right(x + LIST, middle, "Enter", "on", True)
        cv.put(x, middle, words, "paper" if i == row else "soft", i == row)
        y += high if i == row or not (i + 1 < len(p.fixes)) else 2 if not g.small else 1
    if app.message:
        answer(cv, app, x, LIST)
    rest = len(some) - 1
    footer(cv, app, [("↑↓", "Select"), ("Enter", "Do it"), ("U", "Undo"), ("Esc", "Back")], f"{rest} more after this" if rest else "", True)


def building(cv, app):
    g, b, x = grid(cv), app.build, grid(cv).margin
    share = b.share()
    cv.art = "mark-" + ("100" if b.status == 0 else "62" if share >= .62 else "30" if share >= .3 else "4")
    head(cv)
    done = b.status == 0
    name = "Built" if done else "Building" if b.status is None else "Stopped" if b.stopped else "It did not build"
    title(cv, x, g.title, name, "weak" if b.status and not b.stopped else "paper")
    y = 6 if g.small else 10 if g.h >= 34 else 8
    for name, value, state in b.rows():
        if not g.small:
            cv.rule(x, y - 1, BAR)
        cv.put(x, y, name, "dim" if state == "waiting" else "soft", state == "now")
        if value:
            cv.right(x + BAR - 3, y, value, "paper" if state == "now" else "dim", state == "now")
        if state != "waiting":
            cv.put(x + BAR - 1, y, "■", {"done": "on", "now": "paper", "stopped": "weak"}[state])
        y += 1 if g.small else 2
    if not g.small:
        cv.rule(x, y - 1, BAR)
    y += 1 if g.small else 2
    full = round(share * BAR)
    cv.put(x, y, "█" * full, "on")
    cv.put(x + full, y, "█" * (BAR - full), "track")
    passed = clock(b.passed)
    what = "Your image is ready" if done else wrapped(b.what, BAR - len(passed) - 2)[0] if b.what else ""
    cv.put(x, y + 2, what, "dim")
    cv.right(x + BAR, y + 2, passed, "dim")
    if b.status and not b.stopped:
        last = next((line for line in reversed(b.last) if line.strip()), "")
        for i, line in enumerate(wrapped(last, BAR)[:1]):
            cv.put(x, y + 3, line, "weak")
    if b.status is None:
        keys = [("L", "Full log"), ("Esc", "Stop")]
    elif done:
        keys = [("Enter", "Start it"), ("W", "Write to a USB stick"), ("L", "Full log"), ("Esc", "Back")]
    else:
        keys = [("Enter", "Try again"), ("L", "Full log"), ("Esc", "Back")]
    footer(cv, app, keys)


def log(cv, app):
    """The last lines of the build, as it wrote them."""
    g, b = grid(cv), app.build
    room, width = g.keys - 3 - (2 if g.small else 4), g.right - g.margin
    head(cv, "The log is in " + app.log)
    lines = [line[at:at + width] for line in b.last for at in range(0, max(len(line), 1), width)]
    most = max(0, len(lines) - room)
    app.reading = most
    up = app.top["log"] = max(0, min(app.top.get("log", 0), most))
    end = len(lines) - up
    for i, line in enumerate(lines[max(0, end - room):end]):
        cv.put(g.margin, (2 if g.small else 4) + i, line, "soft")
    footer(cv, app, [("↑↓", "Scroll"), ("Esc", "Back")], f"{up} lines below" if up else "")


KEYS = (("↑ ↓", "Select a row"), ("Space", "Turn it on or off"), ("Enter", "Open it, change it or start it"), ("Esc", "One page back"),
        ("Tab", "The next page on the left"), ("B", "Build the image"), ("/", "Find anything"), ("U  R", "Undo, and do it again"), ("S", "Save"),
        ("W", "Save under a name"), ("?", "What the marked row means"), ("Q", "Leave"))


def help_(cv, app):
    g = grid(cv)
    cv.art = "teal"
    head(cv, app.title)
    now = app.marked()
    title(cv, g.margin, g.title, now.name if now else "Help")
    y = g.first
    if now:
        said = [t for t in (now.about, now.more) if t]
        for text in said:
            for line in wrapped(text if text.endswith((".", "=")) or "make " in text[-30:] else text + ".", LIST):
                cv.put(g.margin, y, line, "soft")
                y += 1
        y += 1
    for key, text in KEYS[:g.keys - 1 - y]:
        cv.put(g.margin, y, key, "paper", True)
        cv.put(g.margin + 10, y, text, "dim")
        y += 1
    footer(cv, app, [("Esc", "Back")], app.version and "NØNOS " + app.version)
