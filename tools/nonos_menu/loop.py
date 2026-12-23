# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The loop: draw, wait, take a key; and a make target run on the plain
terminal, with its output and exit status, before the menu comes back."""

import os
import signal
import subprocess
import sys

from .ask import Question
from .canvas import Canvas
from .draw import screen
from .pages import MODULES
from .pages.profile import ask_name

# What a make above this one says of itself; the targets start afresh.
MAKE_ENV = ("MAKEFLAGS", "MFLAGS", "MAKELEVEL", "MAKEOVERRIDES", "GNUMAKEFLAGS")


def leave(app):
    app.quit = True


def save_and_leave(app):
    app.quit = app.save()


def press(app, key):
    """One key, by what is open: a question, the help, the page, then the keys
    every page has."""
    if app.asking:
        app.asking.key(app, key)
    elif app.help:
        app.help = False
    elif MODULES[app.page].key(app, key):
        return
    elif key in ("tab", "backtab"):
        app.open(app.page + (1 if key == "tab" else -1))
    elif key in tuple("1234567"):
        app.open(int(key) - 1)
    elif key == "s":
        app.save()
    elif key == "u":
        app.undo()
    elif key == "U":
        app.redo()
    elif key == "w":
        ask_name(app)
    elif key == "?":
        app.help = True
    elif key == "q":
        quit_or_ask(app)


def quit_or_ask(app):
    """Leave; when the choice differs from its file, ask what becomes of it. A
    choice nobody touched is not worth a question."""
    if app.unsaved and (app.saved is not None or app.history):
        app.asking = Question("Your choice is not saved.", [("s", "save it and quit", save_and_leave),
                                                            ("q", "quit without it", leave)])
    else:
        app.quit = True


def environment():
    return {k: v for k, v in os.environ.items() if k not in MAKE_ENV}


def run(words, root, stdin=None):
    """Run a command on the plain terminal and wait for Enter; its exit status.
    Ctrl-C reaches the command and not the menu."""
    line = " ".join(words)
    print(f"\n{line}\n" + "-" * len(line), flush=True)
    was = signal.signal(signal.SIGINT, lambda *_: None)
    try:
        try:
            status = subprocess.run(words, cwd=root, env=environment(), check=False).returncode
        except OSError as e:
            print(f"{words[0]}: {e.strerror}")
            status = 127
        status = status if status >= 0 else 128 - status
        print(f"\n{line}: " + (f"ended with exit status {status}" if status else "done, exit status 0"))
        print("Enter goes back to the menu. ", end="", flush=True)
        (stdin or sys.stdin).readline()
    finally:
        signal.signal(signal.SIGINT, was)
    return status


def act(app, terminal):
    """Leave the screen for the action asked for, and come back."""
    words, target = app.action
    app.action = None
    terminal.stop()
    try:
        app.results[target] = status = run(words, app.root)
    finally:
        terminal.start()
    app.open("Run")
    app.say(f"make {target} is done" if status == 0 else f"make {target} ended with exit status {status}", bad=status != 0)
    app.look()


def loop(app, terminal, ascii_only=False):
    """Until the menu is left. An end of input leaves without saving."""
    while not app.quit:
        canvas = Canvas(*terminal.size(), ascii_only=ascii_only)
        screen(canvas, app)
        terminal.draw(canvas)
        key = terminal.key()
        if key is None:
            continue
        if key == "ctrl-c" and not app.asking:
            raise KeyboardInterrupt
        if key == "ctrl-z":
            terminal.suspend()
        elif key == "ctrl-l":
            terminal.shown = []
        elif key == "eof":
            return
        else:
            press(app, key)
        if app.action:
            act(app, terminal)
