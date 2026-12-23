# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The loop: draw, wait, take a key. make image runs behind the menu; every
other target has the plain terminal, with its output and exit status, before
the menu comes back."""

import signal
import subprocess
import sys

from . import acts, record, runs
from .builder import LOG, Builder, environment
from .canvas import Canvas
from .facts.steps import Steps
from .hands import press
from .screens import screen


def on_terminal(commands, root, stdin=None):
    """Run commands on the plain terminal and wait for Enter; the exit status
    of the first that fails, or 0. Ctrl-C reaches the command and not the menu."""
    was = signal.signal(signal.SIGINT, lambda *_: None)
    status = 0
    try:
        for words in commands:
            print("\n" + " ".join(words) + "\n", flush=True)
            try:
                status = subprocess.run(words, cwd=root, env=environment(), check=False).returncode
            except OSError as e:
                print(f"{words[0]}: {e.strerror}")
                status = 127
            status = status if status >= 0 else 128 - status
            if status:
                break
        print(f"\nIt ended with exit status {status}." if status else "\nDone.")
        print("Press Enter to go back to the menu. ", end="", flush=True)
        (stdin or sys.stdin).readline()
    finally:
        signal.signal(signal.SIGINT, was)
    return status


def act(app, terminal):
    """Do the action asked for."""
    commands, target = app.action
    app.action = None
    if target == "image":
        app.say("")
        names = {word: m.label for m in app.cat.metas.values() for word in (m.handle, m.program, m.slug) if word}
        app.build, app.stage = Steps(names), "building"
        app.of = app.saved or app.choice
        app.builder = Builder(commands[0], app.root, app.build, terminal.wake)
        return
    terminal.stop()
    try:
        status = on_terminal(commands, app.root)
    finally:
        terminal.start()
    if target:
        app.results[target] = status
    if target == "boot-image" and status == 0 and app.same_image():
        record.note(app.root, record.key(app.choice, app.cat), "opened")
    app.say("" if status == 0 else f"It ended with exit status {status}.", bad=status != 0)
    app.look()


def loop(app, terminal, ascii_only=False):
    """Until the menu is left. An end of input leaves without saving."""
    app.log, counted = LOG, None
    try:
        while not app.quit:
            app.size = terminal.size()
            canvas = Canvas(*app.size, ascii=ascii_only)
            screen(canvas, app)
            terminal.draw(canvas)
            running = app.build is not None and app.build.status is None
            if app.build is not None and not running and counted is not app.build:
                counted = app.build
                runs.ended(app, app.build.status)
            key = terminal.key(1 if running else None)
            if key is None:
                continue
            if key == "ctrl-c" and not app.asking:
                if running:
                    key = "esc"
                elif not app.unsaved or app.stage == "start":
                    raise KeyboardInterrupt
                else:
                    acts.quit_or_ask(app)
                    continue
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
    finally:
        if app.builder:
            app.builder.stop()
