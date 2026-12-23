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
"""The steps of one application in the CMP-APP walk, built the same way for
each so every application is timed alike: Super, its name typed, Return,
a wait for its window to hold for 2 s, timed as `<name> start`, then
Alt+F4 and a wait for the desktop. An application that keeps redrawing,
as System Monitor redraws its graphs each second, sets a larger "still",
the pixels that may change while its window counts as holding."""

import os

import walk
from screen import png

SCREEN = [0, 0, 1280, 800]


def steps(name, search, still=200):
    held = lambda settle, timeout: {"wait": "change", "box": SCREEN, "settle": settle, "timeout": timeout}
    return [{"key": "meta_l"}, held(1, 30), {"type": search}, held(1, 30),
            {"key": "ret"}, dict(held(2, 60), label=f"{name} start", still=still), {"key": "alt+f4"}, held(2, 30)]


# The step of the walk at which an application is open: one that stops at
# or after it is closed before the next walk.
OPENED = 5


LATE_S = 15


def clear(g):
    """Escape, then Alt+F4 twice: the overview left, or the tour answered,
    and whatever window is open closed."""
    for k in (["esc"], ["alt", "f4"], ["alt", "f4"]):
        g.send(k, (1280, 800))
        g.sleep(1.5)


def run_all(g, apps, out):
    """Each of `apps`, (name, search, still), walked in turn on guest `g`:
    (figures, why each that stopped stopped). GNOME's welcome tour and its
    Install window come up at their own time after setup, and a session
    starts in the overview, where Alt+F4 closes nothing; so before each one
    the screen is cleared, and before the first twice, LATE_S apart. One that stops keeps
    its frame in OUT and is left: the overview closed, and the application
    too if it opened."""
    figures, stops = [], []
    for i, (name, search, still) in enumerate(apps):
        # The Install window comes up late, around the first walk, so the
        # first is cleared twice, LATE_S apart.
        for _ in range(2 if i == 0 else 1):
            clear(g)
            if i == 0:
                g.sleep(LATE_S)
        got, at = walk.run(g, steps(name, search, still))
        figures += got
        if at is not None:
            with open(os.path.join(out, f"stopped-{search.replace(' ', '-')}-{at}.png"), "wb") as f:
                f.write(png(g.frame()))
            stops.append(f"{name} stopped at step {at}")
            for k in [["esc"], ["esc"]] + ([["alt", "f4"]] if at >= OPENED else []):
                g.send(k, (1280, 800))
                g.sleep(1.5)
    return figures, stops
