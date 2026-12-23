# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The make targets, whether this machine can run each, and starting one. The
loop leaves the full screen for it and comes back when it is done."""

from .. import disks
from ..ask import Prompt, Question
from ..draw import MARGIN, heading, pairs, paragraph, scroll_mark
from ..targets import ALL, BY_NAME, GROUPS, command

WORDS = {"yes": ("●", "ready", "accent"), "first": ("◇", "not yet", "text"), "no": ("○", "not here", "danger"), "": ("·", "", "dim")}


def rows():
    """[(group, None) or (group, target)]"""
    out = []
    for group, targets in GROUPS:
        out.append((group, None))
        out += [(group, t) for t in targets]
    return out


def state(app, target):
    """(glyph, word, role): what the doctor says, or how its last run ended."""
    if target.name == "seal":
        return "·", "maintainers", "dim"
    if not app.machine.read:
        return "·", "looking", "dim"
    glyph, word, role = WORDS[app.machine.state(target.name)]
    if target.name in app.results:
        status = app.results[target.name]
        return (glyph, "done", "accent") if status == 0 else (glyph, f"ended {status}", "danger")
    return glyph, word, role


def picked(app):
    return ALL[app.row("run", len(ALL))]


def draw(cv, app):
    y = heading(cv, 3, MARGIN, "Run", "each starts a make target and shows its real output", cv.w - 2 * MARGIN)
    wide, target = cv.w >= 110, picked(app)
    width = cv.w * 11 // 20 if wide else cv.w - 2 * MARGIN
    tall = wide and cv.h >= 44
    if tall:
        two_lines(cv, app, y, width)
    else:
        listing(cv, app, target, y, width)
    if wide:
        detail(cv, app, target, MARGIN + width + 4, y, cv.w - width - 4 - 2 * MARGIN, cv.h - 4)
    else:
        detail(cv, app, target, MARGIN, cv.h - 7, width, cv.h - 2)


def one(cv, app, y, target, width):
    glyph, word, role = state(app, target)
    cv.put(y, MARGIN + 2, glyph, role)
    cv.put(y, MARGIN + 4, "make " + target.name, "text")
    cv.put(y, MARGIN + 21, word, role)
    cv.put(y, MARGIN + 34, target.about, "text" if cv.h >= 44 and cv.w >= 110 else "dim", width - 34)
    if target == picked(app):
        cv.select(y, MARGIN, width)


def two_lines(cv, app, y, width):
    """Each target with a second line: what it waits for, or what signs it."""
    for group, targets in GROUPS:
        cv.put(y, MARGIN, group, "accent")
        for i, t in enumerate(targets):
            one(cv, app, y + 1 + 2 * i, t, width)
            stuck = app.machine.state(t.name) in ("no", "first")
            cv.put(y + 2 + 2 * i, MARGIN + 34, app.machine.says(t.name)[0] if stuck else t.signs, "dim", width - 34)
        y += 2 + 2 * len(targets)


def listing(cv, app, target, y, width):
    wide, items = cv.w >= 110, rows()
    room = cv.h - 4 - y if wide else cv.h - 8 - y
    at = next(i for i, (_, t) in enumerate(items) if t == target)
    top = app.window("run", at, len(items), room)
    top = 0 if top == 1 else top
    for i, (group, t) in enumerate(items[top:top + room]):
        if t is None:
            cv.put(y + i, MARGIN, group, "accent")
            continue
        one(cv, app, y + i, t, width)
    scroll_mark(cv, y - 1, MARGIN + width, top, room, len(items))


def detail(cv, app, target, x, y, width, end):
    wide = cv.w >= 110
    said = [] if target.name == "seal" else app.machine.says(target.name)
    if wide:
        cv.put(y, x, "make " + target.name, "title")
        y = paragraph(cv, y + 1, x, target.about[:1].upper() + target.about[1:] + ".", width) + 1
    level = {"no": "danger", "first": "accent"}.get(app.machine.state(target.name), "dim")
    for line in said:
        if y < end:
            y = paragraph(cv, y, x, line[:1].upper() + line[1:] + ("" if line.endswith(".") else "."), width, level,
                          max(1, min(4 if wide else 2, end - y)))
    if said and wide:
        y += 1
    if y < end:
        y = paragraph(cv, y, x, target.keys, width, "text", end - y)
    if wide and y + 2 < end:
        if target.boots:
            c = app.choice
            y = pairs(cv, y + 1, x, [("CPUs", c.smp or "default", "text"), ("IOMMU", c.iommu, "text"), ("Display", c.gpu, "text")],
                      width, 10)
        if target.name in app.results:
            paragraph(cv, y + 1, x, f"Its last run ended with exit status {app.results[target.name]}.", width, "accent")


def key(app, name):
    if app.move("run", name, len(ALL)):
        return True
    if name in ("enter", " "):
        start(app, picked(app))
        return True
    if name == "r":
        app.look()
        app.say("looking at this machine again")
        return True
    return False


def start(app, target):
    """Start a target, or say why not; a choice that is not saved is asked about first."""
    if target.name == "seal":
        app.say("make seal needs the release keys, so it is run by hand; make image needs none")
        return
    if app.machine.state(target.name) == "no":
        app.say(f"make {target.name} cannot run here: {app.machine.says(target.name)[0]}", bad=True)
        return
    if target.config and app.unsaved and (app.saved or target.name == "image"):
        def save_and_go(a):
            if a.save():
                go(a, target)
        answers = [("s", "save it first", save_and_go)]
        if app.saved:
            answers.append(("n", "go on with the saved one", lambda a: go(a, target)))
        app.asking = Question(f"make {target.name} reads {app.file}, and your choice is not saved.", answers)
        return
    go(app, target)


def go(app, target):
    if target.name == "usb":
        ask_image(app)
    else:
        app.action = (command(target), target.name)


def ask_image(app):
    there = disks.written(app.root)
    if not there:
        app.say("there is no image to write yet: make dev-image seals one with throwaway keys", bad=True)
        return
    others = f"{len(there) - 1} more under target/" if len(there) > 1 else "enter takes it"
    app.asking = Prompt("Image:", ask_disk, there[0], others)


def ask_disk(app, image):
    if not image:
        return
    seen = "   ".join(f"{dev} {what}" for dev, what in disks.removable())

    def then(a, disk):
        if disk:
            a.action = (command(BY_NAME["usb"], extra=[f"DISK={disk}", f"USB_IMG={image}"]), "usb")
    app.asking = Prompt("Disk to overwrite:", then, "", "removable here: " + seen if seen else "a whole disk, such as /dev/sdb")


def hints(_app):
    return [("↑↓", "move"), ("enter", "start it"), ("r", "look at the machine again"), ("s", "save"), ("tab", "next page"),
            ("?", "keys"), ("q", "quit")]
