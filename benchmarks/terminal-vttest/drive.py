# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The terminal side of a vttest run: vttest in a pty of 80 by 24, what it
writes fed to a terminal (vt-session, nonos_vt), what the terminal answers
written back, and the screen read out whenever vttest stops to wait. The
walk is fixed: each test of the main menu in turn, each item of a menu
inside a test, a RETURN wherever vttest asks for one, 0 where an item
offers to run again or a menu is done, and no other key, so
every terminal fed the same walk sees the same screens."""

import fcntl
import os
import re
import select
import struct
import subprocess
import termios
import time

PAUSE = "Push <RETURN>"
MENU = "Enter choice number"
# Only the main menu lists this item; any other menu is one inside a test.
MAIN = "Test of cursor movements"
# A known-bug item asks whether to show the bug again; 0 leaves it.
AGAIN = "Enter 0 to exit"
ITEMS = re.compile(r"Enter choice number \(0 - (\d+)\)")
# The main menu tests that run with no input but RETURN: 5 (keyboard) asks
# for keys pressed, 12 (setup) changes the run, 0 ends it.
TESTS = (1, 2, 3, 4, 6, 7, 8, 9, 10, 11)
QUIET_S = 0.4


class Session:
    """vt-session over pipes: feed(bytes) -> replies, screen() -> text."""

    def __init__(self, binary):
        self.p = subprocess.Popen([binary, "80", "24"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    def _answer(self, tag):
        head = self.p.stdout.readline().decode().split()
        if len(head) != 2 or head[0] != tag:
            raise RuntimeError(f"vt-session answered {head!r}, not {tag}")
        return self.p.stdout.read(int(head[1]))

    def feed(self, data):
        self.p.stdin.write(b"D %d\n" % len(data) + data)
        self.p.stdin.flush()
        return self._answer("R")

    def screen(self):
        self.p.stdin.write(b"S\n")
        self.p.stdin.flush()
        return self._answer("T").decode(errors="replace")

    def close(self):
        self.p.stdin.close()
        self.p.wait()


def spawn(vttest):
    """vttest on a new pty of 80 by 24, its controlling terminal; (process, master fd)."""
    master, slave = os.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))

    def own_tty():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    p = subprocess.Popen([vttest, "24x80.80"], stdin=slave, stdout=slave, stderr=slave,
                         env=dict(os.environ, TERM="xterm"), preexec_fn=own_tty, close_fds=True)
    os.close(slave)
    return p, master


def settle(master, session, limit):
    """Relay until vttest has been quiet QUIET_S on a screen that is not
    blank, or `limit` s pass; the screen. A reset test clears the screen and
    waits before it draws again, and a blank screen is never a step."""
    end = time.monotonic() + limit
    while True:
        screen = _quiet(master, session, end)
        if screen.strip() or time.monotonic() >= end:
            return screen


class Tee:
    """Another terminal shown the same walk: what vttest writes goes to it
    too, and its replies, not those of vt-session, go back to vttest, so
    vttest talks to that terminal alone. vt-session still reads the screen,
    only to decide the next key of the walk."""

    def __init__(self, to_term, from_term):
        self.to_term, self.from_term = to_term, from_term


# Set by a walk shown to another terminal (xterm_walk.py); None otherwise.
TEE = None


def _quiet(master, session, end):
    last = time.monotonic()
    while time.monotonic() < end and time.monotonic() - last < QUIET_S:
        fds = [master] + ([TEE.from_term] if TEE else [])
        ready, _, _ = select.select(fds, [], [], 0.05)
        if TEE and TEE.from_term in ready:
            answer = os.read(TEE.from_term, 65536)
            if answer:
                os.write(master, answer)
        if master in ready:
            try:
                data = os.read(master, 65536)
            except OSError:
                break
            if not data:
                break
            if TEE:
                os.write(TEE.to_term, data)
            reply = session.feed(data)
            if reply and not TEE:
                os.write(master, reply)
            last = time.monotonic()
    return session.screen()


def paused(screen):
    """Whether vttest waits for RETURN: `Push <RETURN>` anywhere on the
    screen, where a full-screen pattern puts it, or a last line that asks
    for keys and ends with RETURN, of which the walk presses none."""
    lines = [l for l in screen.splitlines() if l.strip()]
    return PAUSE in screen or (bool(lines) and "RETURN" in lines[-1])


def pauses(master, session, screen, save, test, n, limit, per_test):
    """RETURN at every pause until a menu shows; (screens saved in all,
    the screen now, or None when it stopped on something else)."""
    while n < per_test:
        if paused(screen) or AGAIN in screen:
            n += 1
            save(test, n, screen)
            os.write(master, b"0\r" if AGAIN in screen else b"\r")
        elif MENU in screen:
            return n, screen
        else:
            save(test, "stop", screen)
            return n, None
        screen = settle(master, session, limit)
    return n, None


def submenu(master, session, screen, save, test, n, limit, per_test):
    """Each item of a menu inside a test, in order, then 0 to leave it;
    (screens saved in all, the screen after, or None when an item stopped
    on a screen that is neither a pause nor a menu)."""
    items = ITEMS.search(screen)
    for i in range(1, int(items[1]) + 1 if items else 0):
        os.write(master, f"{i}\r".encode())
        n, screen = pauses(master, session, settle(master, session, limit), save, test, n, limit, per_test)
        if screen is None:
            return n, None
        if MAIN in screen:
            return n, screen
    os.write(master, b"0\r")
    return n, settle(master, session, limit)


def walk(vttest, term_bin, save, limit=60, per_test=400):
    """Run every test of TESTS; save(test, n, screen) for each pause. The
    number of screens per test, or the reason a test stopped."""
    p, master = spawn(vttest)
    session, counts = Session(term_bin), {}
    try:
        screen = settle(master, session, limit)
        for t in TESTS:
            if MENU not in screen:
                counts[t] = "the main menu did not come back"
                break
            os.write(master, f"{t}\r".encode())
            n, screen = pauses(master, session, settle(master, session, limit), save, t, 0, limit, per_test)
            if screen is not None and MAIN not in screen:
                n, screen = submenu(master, session, screen, save, t, n, limit, per_test)
                if screen is not None and MAIN not in screen:
                    n, screen = pauses(master, session, screen, save, t, n, limit, per_test)
            if screen is None:
                counts[t] = f"stopped after {n} screens on one that is neither a pause nor a menu"
                screen = settle(master, session, limit)
            else:
                counts[t] = n
    finally:
        p.kill()
        p.wait()
        os.close(master)
        session.close()
    return counts
