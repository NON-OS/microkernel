# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pages of the menu that was there (the loader, the keys, the tries,
the personal settings, the build and the rest), run as they are by their own
loop on the terminal of the instrument: their colours are those of the
instrument (look.MENU), and their head and line of keys give way to its bars.
Leaving them comes back to caps. :make TARGET starts a target of make the way
their Build page does, and shows its steps."""

import time

from nonos_menu.screens.frame import Grid, LEAST

from . import bars

TARGETS = ("image", "run", "usb", "test", "status", "doctor", "release")
WAIT = 30                       # seconds the rules of the kernel may take to be read before a build


class Bar:
    """What bars.bottom reads, taken from a page of the menu."""

    def __init__(self, menu):
        self.prompt = None
        self.message, self.bad = menu.message, menu.bad


def where(menu):
    """The page in front, as the top bar names it."""
    if menu.help:
        return "help"
    if menu.stage != "page":
        return menu.stage
    try:
        return menu.page().title.lower()
    except (AttributeError, KeyError, IndexError):
        return "?"


def overlay(cv, menu, scope):
    """The bars of the instrument over a drawn page: the head and the keys of the page go."""
    if cv.w < LEAST[0] or cv.h < LEAST[1]:
        return
    g = Grid(cv.w, cv.h)
    cv.blank(0, 0 if g.small else 2, cv.w, 1)
    if not menu.asking:
        cv.blank(0, g.keys, cv.w, 1)
    tree = scope.tree
    bars.top(cv, f"menu  {where(menu)}", [tree.version, menu.title + ("*" if menu.unsaved else ""), tree.arch])
    rows = len(menu.page().rows) if menu.stage == "page" and not menu.help else 0
    bars.bottom(cv, Bar(menu), f"{menu.row(menu.listing, rows) + 1}/{rows}" if rows else "-")


def run(scope, terminal, ascii_only=False, target=None):
    """The pages until they are left, then back to caps with what they saved."""
    from nonos_config import store
    from nonos_menu import runs
    from nonos_menu.app import App
    from nonos_menu.loop import act, loop
    from nonos_menu.machine import Reader
    tree = scope.tree
    root = str(tree.root)
    reader = Reader(root, store.saved(root), terminal.wake, tree.cat)
    menu = App(tree.cat, root, tree.version, refused=reader.refused, machine=lambda: reader.now)
    menu.look = reader.ask
    terminal.overlay = lambda cv: overlay(cv, menu, scope)
    try:
        reader.ask()
        if target:
            start(menu, target, runs, act, terminal)
        loop(menu, terminal, ascii_only)
    except KeyboardInterrupt:
        pass
    finally:
        terminal.overlay = None
        terminal.shown = []
        reader.close()
    if menu.saved is not None and not menu.unsaved:
        scope.written = True
    scope.name, scope.choice, scope.path = tree.choice()
    scope.saved = scope.choice
    scope.screen = "caps"


def start(menu, target, runs, act, terminal):
    """A target of make, as Enter on its row of the Build page starts it."""
    menu.stage = "page"
    limit = time.time() + WAIT
    while menu.refusals() is None and time.time() < limit:
        time.sleep(0.1)
    runs.run(menu, target)
    if menu.action:
        act(menu, terminal)
