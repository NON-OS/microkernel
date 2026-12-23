# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The first page: the next sensible step, what this machine can do, and the
configuration as it stands."""

from nonos_config.catalogue import GROUPS

from ..draw import MARGIN, pairs, paragraph
from ..machine import digest
from ..targets import BY_NAME
from . import run
from .carried import carried

SHOWN = ("image", "boot-image", "dev-image", "dev-boot", "check", "usb")
MARKS = {"ok": ("●", "accent"), "note": ("◇", "text"), "no": ("○", "danger")}


def next_step(app):
    """(title, what to know, what Enter says, what Enter does)"""
    m = app.machine
    page = lambda name: lambda a: a.open(name)
    if app.problems:
        return ("Look at your configuration", f"{app.file}: {app.problems[0]}", "review it", page("Review"))
    if m.read and (m.state("image") == "no" and m.state("build") == "no"):
        return ("Make this machine ready", (m.says("build") or [""])[0], "see every target", page("Run"))
    if app.saved is None:
        return ("Choose a profile", f"There is no {app.file} yet. A profile is a starting point; change what you like, "
                "then save it.", "choose one", page("Profile"))
    if app.unsaved:
        n = len(app.changes())
        return ("Review and save", f"{n} change{'s are' if n > 1 else ' is'} not in {app.file} yet.", "review", page("Review"))
    if app.refusals():
        return ("Change what the kernel refuses", app.refusals()[0], "review it", page("Review"))
    if m.read and m.built and m.built == digest(app.path) and m.state("boot-image") == "yes":
        return ("Boot your image", "The last make image built this configuration.", "make boot-image",
                lambda a: run.start(a, BY_NAME["boot-image"]))
    return ("Build your image", f"{app.file} is saved, and no image of it is built yet." if m.read else
            f"{app.file} is saved.", "make image", lambda a: run.start(a, BY_NAME["image"]))


def draw(cv, app):
    title, said, does, _ = next_step(app)
    wide, tall = cv.w >= 110, cv.h >= 30
    y = 3
    cv.put(y, MARGIN, "Next", "accent")
    cv.put(y, MARGIN + 7, title, "title")
    y = paragraph(cv, y + 1, MARGIN + 7, said, min(cv.w - 2 * MARGIN - 7, 100), "text", 2)
    cv.line(y, MARGIN + 7, [("enter", "key"), (" " + does, "dim")])
    y += 2 + tall
    if wide:
        width = (cv.w - 2 * MARGIN - 6) * 5 // 9
        left = targets(cv, app, MARGIN, y, width)
        x = MARGIN + width + 6
        end = machine(cv, app, x, y, cv.w - x - MARGIN)
        right = configuration(cv, app, x, end + 1, cv.w - x - MARGIN)
        if cv.h >= 40:
            carried(cv, app, "What your image carries", app.choice.on, max(left, right) + 1, cv.h - 3)
        return
    end = targets(cv, app, MARGIN, y, cv.w - 2 * MARGIN)
    half = (cv.w - 2 * MARGIN) // 2
    machine(cv, app, MARGIN, end + 1, half - 2)
    configuration(cv, app, MARGIN + half, end + 1, half)


def targets(cv, app, x, y, width):
    cv.put(y, x, "What you can do here", "title")
    y += 1 + (cv.h >= 40)
    for name in SHOWN:
        glyph, word, role = run.state(app, BY_NAME[name])
        cv.put(y, x, glyph, role)
        cv.put(y, x + 2, "make " + name, "text")
        cv.put(y, x + 19, word, role)
        why = app.machine.says(name) if app.machine.state(name) in ("no", "first") else []
        text = why[0] if why else BY_NAME[name].about
        if cv.w >= 110:
            y = paragraph(cv, y, x + 30, text, width - 30, "text" if why else "dim", 3)
        else:
            cv.put(y, x + 30, text, "text" if why else "dim", width - 30)
            y += 1
    return y


def machine(cv, app, x, y, width):
    cv.put(y, x, "This machine", "title")
    y += 1 + (cv.h >= 40)
    if not app.machine.read:
        cv.put(y, x, "looking at it…", "dim")
        return y + 1
    for level, what in app.machine.lines:
        if y >= cv.h - 2:
            break
        glyph, role = MARKS[level]
        cv.put(y, x, glyph, role)
        if cv.w >= 110:
            y = paragraph(cv, y, x + 2, what, width - 2, "text", 2)
        else:
            cv.put(y, x + 2, what, "text", width - 2)
            y += 1
    return y


def configuration(cv, app, x, y, width):
    cv.put(y, x, "Your configuration", "title")
    y += 1 + (cv.h >= 40)
    c, cat = app.choice, app.cat
    short = {"system": "System", "driver": "Drivers", "network": "Network", "app": "Applications", "runtime": "Runtimes", "test": "Tests"}
    rows = [("Components", f"{len(c.on)} of {len(cat.metas)}", "text")]
    if cv.w >= 110 and cv.h < 40:
        for group, _ in GROUPS:
            mine = cat.group(group)
            rows.append(("  " + short[group], f"{sum(1 for s in mine if s in c.on)} of {len(mine)}", "dim"))
    rows += [("CPUs", c.smp or "default", "text"), ("IOMMU", c.iommu, "text"), ("Display", c.gpu, "text"),
             ("Rollback", c.rollback, "text")]
    if c.dev:
        rows.append(("Opt-ins", " ".join(sorted(c.dev)), "danger"))
    for row in rows:
        if y < cv.h - 2:
            y = pairs(cv, y, x, [row], width, 15)
    return y


def key(app, name):
    if name in ("enter", " "):
        next_step(app)[3](app)
        return True
    return False


def hints(app):
    return [("enter", next_step(app)[2]), ("tab", "next page"), ("s", "save"), ("?", "keys"), ("q", "quit")]
