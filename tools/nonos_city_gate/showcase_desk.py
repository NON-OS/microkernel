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
"""The hands of the showcase on a booted image: the desktop reached and its
welcome closed, each step of a screen taken as a user takes it, and a
screen held up its --window, the pointer moving through it when the frame
trace is on."""

import itertools
import os
import time

from .console import to_console
from .lines import readings
from .qmp import Qmp
from .run import DESKTOP, OFFER, OFFER_WAIT, TERMINAL_CHORD, City
from .showcase_apps import SHOWN_WAIT, stored
from .showcase_judge import up


class Desktop(City):
    """A booted image at its desktop, the welcome closed, nothing opened."""

    def open(self):
        serial = self.serial
        ready = lambda t: os.path.exists(self.qmp_path) and "[NONOS]" in t
        serial.wait(ready, 2, 600, "the first serial line")
        time.sleep(8)
        self.qmp = Qmp(self.qmp_path)
        serial.wait(lambda t: DESKTOP in t, 6, 200, "the desktop")
        serial.until(OFFER, OFFER_WAIT)
        time.sleep(self.args.settle)
        self.qmp.key("esc", 5)
        self.qmp.key("esc", 8)
        return self


def step(desk, s):
    """Take step `s` of a screen (showcase.SCREENS), failing as RuntimeError
    when what it waits for is not said in time."""
    if s[0] == "key":
        desk.qmp.key(s[1], 4)
    elif s[0] == "open":
        desk.qmp.key(TERMINAL_CHORD, 4)
        to_console(desk.qmp, desk.serial)
        desk.qmp.type(s[1])
        desk.qmp.key("ret", 8)
    elif s[0] == "city":
        desk.serial.wait(lambda t: readings(t), 10, 120, "the City's first [CITY-FT] line")
    elif s[0] == "stored":
        desk.serial.wait(lambda t: stored(t, s[1]), 2, 30, f"Settings' text size step {s[1]} line")
    elif s[0] == "shown":
        desk.serial.wait(lambda t: up(t, s[1], s[2]), 2, SHOWN_WAIT // 2, f"{s[1]}'s first frame line")


def hold(desk, args):
    """Keep the screen up --window seconds; with the frame trace on, move the
    pointer to and fro through it, so frames show input (latency.py)."""
    if not args.frame_trace:
        return time.sleep(args.window)
    end = time.monotonic() + args.window
    for i in itertools.count():
        if time.monotonic() >= end:
            return
        d = 6 if (i // 40) % 2 == 0 else -6
        desk.qmp.move(d, d // 2)
        time.sleep(0.05)
