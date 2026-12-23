# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Starting a target of make: what stands in its way, what is asked before it,
and what a page on a problem offers to put it right."""

from . import disks, record
from .ask import Prompt, Question
from .facts import build, problem


def run(app, target, anyway=False):
    """Start a target, or say why not. One that reads the choice saves it first."""
    if target == "seal":
        app.say("A release is sealed by hand, with keys only the maintainers hold.")
        return
    if app.machine.state(target) == "no":
        app.say(sentence(app.machine.says(target)[0]), bad=True)
        return
    if target in build.SAVES and not anyway:
        app.trouble = "build" if target == "image" else "start"
        if app.refusals() is None:
            app.say("The rules of the kernel are being read. Try again in a moment.")
            return
        if problem.found(app):
            app.stage, app.at["problem"] = "problem", 0
            return
    if target in build.SAVES and app.unsaved and not app.save():
        return
    if target == "usb":
        ask_image(app)
    elif target == "boot-image" and not app.same_image():
        app.asking = Question("The image is of another choice.", [("b", "Build this one", lambda a: run(a, "image")),
                                                                   ("s", "Start the older one", lambda a: go(a, "boot-image"))])
    elif target == "clean":
        app.asking = Question("Delete everything under target?", [("y", "Delete it", lambda a: go(a, "clean"))])
    else:
        go(app, target)


def sentence(text):
    text = text[:1].upper() + text[1:]
    return text if text.endswith(".") else text + "."


def go(app, target):
    app.action = ([["make", target]], target)


def ask_image(app):
    """A stick from the image of this choice, packed first, or from a file there is."""
    if app.same_image():
        ask_disk(app, build.STICK, [["make", "nonos-mk-own-usb-img"]])
        return
    there = disks.written(app.root)
    if not there:
        app.say("There is no image yet. Build it first.", bad=True)
        return
    app.asking = Prompt("Image:", lambda a, image: image and ask_disk(a, image), there[0],
                        f"{len(there) - 1} more under target" if len(there) > 1 else "")


def ask_disk(app, image, before=()):
    seen = disks.removable()

    def then(a, disk):
        if disk:
            a.action = ([*before, ["make", "usb", f"DISK={disk}", f"USB_IMG={image}"]], "usb")
    app.asking = Prompt("Disk to overwrite:", then, "", "Here: " + "  ".join(f"{d} {what}" for d, what in seen[:2]) if seen else "Such as /dev/sdb")


def fix(app, act):
    """Do what a problem page offers."""
    kind, c, cat = act[0], app.choice, app.cat
    if kind in ("mend", "fix"):
        some = cat.first(act[1]) or cat.meets(act[1])[:1] if kind == "mend" else act[1]
        on = set(c.on)
        for slug in some:
            on |= {slug, *cat.wanted(slug, on)}
        app.change(c.but(on=frozenset(on), **dict(act[2] if kind == "fix" else ())))
    elif kind == "drop":
        app.change(c.but(on=c.on - set(act[1]) | cat.mandatory))
    elif kind == "undo":
        app.undo()
    elif kind == "page":
        app.open(act[1])
        return
    elif kind == "anyway":
        app.stage = "page"
        run(app, "image", anyway=True)
        return
    else:
        app.stage = "page"
        return
    app.at["problem"] = 0
    if not problem.found(app):
        app.stage = "page"
        app.say("It works now.")


def ended(app, status):
    """A build of the menu came to its end."""
    app.results["image"] = status
    if status == 0:
        record.note(app.root, record.key(app.of or app.saved or app.choice, app.cat), "built")
    app.look()
