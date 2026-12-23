# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The terminal: its full-screen page, the keys and signals that arrive, and
the way back. Whatever ends the menu, a key, an error or a signal that can be
caught, leaves the terminal as it was found."""

import os
import select
import shutil
import signal
import sys
import termios
import tty

from . import able, paint
from .keys import PASTE, decode
from .theme import Theme

# Its own page, no cursor, no wrap; the mouse; a frame shown whole.
ENTER = "\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1000h\x1b[?1006h\x1b[?2004h"
LEAVE = "\x1b[0m\x1b[?2004l\x1b[?1006l\x1b[?1000l\x1b[?7h\x1b[?25h\x1b[?1049l"
FRAME = ("\x1b[?2026h", "\x1b[?2026l")
ENDS = (signal.SIGTERM, signal.SIGHUP, signal.SIGINT)
ESCAPE_WAIT = 0.05                          # a lone Escape is one after this


class Ended(BaseException):
    """A signal that ends the menu; no `except Exception` swallows it."""

    def __init__(self, number):
        super().__init__(number)
        self.number = number


class Terminal:
    def __init__(self, stdin=None, stdout=None, plain=False):
        self.plain, self.theme, self.way, self.cell = plain, Theme(0), "bare", (0, 0)
        self.sent, self.placed = {}, []    # the pictures the terminal holds, and where they are
        self.fd = (stdin or sys.stdin).fileno()
        self.out = (stdout or sys.stdout).fileno()
        self.was = None                    # the mode found, while ours is on
        self.shown = []                    # the lines on the screen now
        self.bytes, self.keys = b"", []
        self.wake_r, self.wake_w = os.pipe()
        for fd in (self.wake_r, self.wake_w):
            os.set_blocking(fd, False)
        self.old = {}

    def __enter__(self):
        # The signal itself writes to the pipe, so one that arrives just before
        # select() starts to wait still ends the wait.
        self.old_wakeup = signal.set_wakeup_fd(self.wake_w, warn_on_full_buffer=False)
        for number in ENDS:
            self.old[number] = signal.signal(number, self._end)
        self.old[signal.SIGWINCH] = signal.signal(signal.SIGWINCH, lambda *_: None)
        try:
            self.start()
        except BaseException:
            self.__exit__()
            raise
        return self

    def __exit__(self, *_):
        self.stop()
        for number, was in self.old.items():
            signal.signal(number, was)
        signal.set_wakeup_fd(self.old_wakeup)

    def _end(self, number, _frame):
        raise Ended(number)

    def start(self):
        """Take the screen; what was typed ahead is kept."""
        if self.was is None:
            self.was = termios.tcgetattr(self.fd)
            tty.setraw(self.fd, termios.TCSADRAIN)
            self.write(ENTER)
            got = able.ask(self.fd, self.out, plain=self.plain)
            self.theme, self.way, self.cell = Theme(got.colours, got.light), got.way, got.cell
            self.bytes += got.typed
        self.shown = []

    def stop(self):
        """Give the screen back."""
        if self.was is not None:
            was, self.was = self.was, None
            try:
                self.write(paint.drop(self.sent) + LEAVE)
                self.sent, self.placed = {}, []
            finally:
                termios.tcsetattr(self.fd, termios.TCSADRAIN, was)

    def suspend(self):
        """Ctrl-Z: stop every process of the job, as the terminal would, and
        take the screen back when the shell goes on with it."""
        self.stop()
        os.killpg(os.getpgrp(), signal.SIGTSTP)
        self.start()

    def write(self, text):
        data = text.encode("utf-8", "replace")
        while data:
            data = data[os.write(self.out, data):]

    def wake(self):
        """Make key() return, from another thread."""
        try:
            os.write(self.wake_w, b"x")
        except OSError:
            pass

    def size(self):
        try:
            size = os.get_terminal_size(self.out)
        except OSError:
            size = shutil.get_terminal_size()
        return (size.columns or 80, size.lines or 24)

    def draw(self, canvas):
        """Show a canvas, writing only the rows and pictures that changed."""
        out, spots = [], []
        if self.way == "pictures":
            for number, data, spot, what in paint.placements(canvas, self.theme, self.cell):
                spots.append(spot)
                if self.sent.get(number) != what:
                    out.append(paint.drop([number]) + paint.send(number, data()))
                    self.sent[number], self.placed = what, []
        lines = paint.rows(canvas, self.theme, self.way)
        if len(lines) != len(self.shown) or canvas.w != getattr(self, "width", 0):
            self.shown, self.width, self.placed = [None] * len(lines), canvas.w, []
            out.append("\x1b[0m\x1b[2J")
        if spots != self.placed:
            out += [f"{paint.APC}a=d,d=a,q=2{paint.ST}", *spots]
            self.placed = spots
        out += [f"\x1b[{y + 1};1H{line}" for y, line in enumerate(lines) if line != self.shown[y]]
        if out:
            self.write(FRAME[0] + "".join(out) + FRAME[1])
        self.shown = lines

    def key(self, wait=None):
        """The next key; None when something else woke the menu or `wait`
        seconds went by; "eof" when the terminal is gone."""
        while not self.keys:
            ready, _, _ = select.select([self.fd, self.wake_r], [], [], ESCAPE_WAIT if self.bytes else wait)
            if not ready and (not self.bytes or self.bytes.startswith(PASTE[0])):
                return None
            if self.wake_r in ready:
                os.read(self.wake_r, 4096)
                return None
            if self.fd in ready:
                try:
                    data = os.read(self.fd, 4096)
                except OSError:
                    data = b""
                if not data:
                    return "eof"
                self.bytes += data
            self.keys, self.bytes = decode(self.bytes, final=not ready)
        return self.keys.pop(0)
