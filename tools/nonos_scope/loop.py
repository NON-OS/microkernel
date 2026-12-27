# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The full screen: the terminal of nonos_menu (its modes, keys, signals and
the way back) painted with the colours of the instrument."""

from nonos_menu.canvas import Canvas
from nonos_menu.terminal import Terminal

from . import look, screens


class Screen(Terminal):
    """The menu's terminal; its rows are painted by look, and no picture is sent."""

    overlay = None                      # what the pages of the menu draw over theirs

    def draw(self, canvas):
        if self.overlay is not None:
            self.overlay(canvas)
        colours = {24: 2 ** 24}.get(self.theme.colours, self.theme.colours)
        lines = look.rows(canvas, colours)
        out = []
        if len(lines) != len(self.shown) or canvas.w != getattr(self, "width", 0):
            self.shown, self.width = [None] * len(lines), canvas.w
            out.append("\x1b[0m\x1b[2J")
        out += [f"\x1b[{y + 1};1H{line}" for y, line in enumerate(lines) if line != self.shown[y]]
        if out:
            self.write("\x1b[?2026h" + "".join(out) + "\x1b[?2026l")
        self.shown = lines


def run(app, terminal, ascii_only=False):
    """Until the instrument is left; what it asks to open next, or None."""
    while not app.quit and app.opened is None:
        app.size = terminal.size()
        cv = Canvas(*app.size, ascii=ascii_only)
        screens.draw(cv, app)
        terminal.draw(cv)
        key = terminal.key()
        if key is None:
            continue
        if key == "eof":
            return None
        if key == "ctrl-c":
            if app.unsaved:
                app.say("unsaved  :w  :q!", True)
                continue
            return None
        if key == "ctrl-z":
            terminal.suspend()
        elif key == "ctrl-l":
            terminal.shown = []
        elif not isinstance(key, tuple):
            app.press(key)
    return app.opened
