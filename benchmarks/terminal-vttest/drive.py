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
every terminal fed the same walk sees the same screens. The bytes between
vttest and the terminal are relay.py's."""

import os
import re

from relay import Session, settle, spawn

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
