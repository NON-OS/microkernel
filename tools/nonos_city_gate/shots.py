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
"""The art directions as booted shots: the City opened over its 16-agent
recorded log, one screendump of each look, D pressed until the City shows it. Each
shot waits for the City to say it painted that look ([CITY-LOOK]), since at
3840x2160 a frame can outlast any fixed wait, and the shots must differ
from each other by more than the clock."""

import os
import time

from nonos_selftest import frame

from .run import City

LOOKS = ("ascii", "neon", "model", "blueprint")
# The names the City says each look by (capsule_city city/looks.rs).
NAMES = {"ascii": "ASCII city", "neon": "Neon megacity", "model": "Model city", "blueprint": "Blueprint"}
# Two looks of one city differ over far more of the screen than the clock,
# the only moving text of the HUD, which is under one percent of it.
DIFFER = 0.05
STEP = 7


def names(out, size):
    """Where the shot of each look goes, beside `out`."""
    base = os.path.splitext(os.path.abspath(out))[0]
    return [f"{base}-{look}-{size}.png" for look in LOOKS]


def judge(path):
    """Fail the gate when the shot at `path` shows nothing: one colour over
    nearly all of it is a black or blank City, which a frame-time reading
    alone would have let pass."""
    with open(path, "rb") as f:
        why = frame.dark(f.read())
    if why:
        raise RuntimeError(f"{why}: {path}")


def painted(log, look):
    """How many times the City said it painted `look`."""
    return log.count(f"[CITY-LOOK] {NAMES[look]} painted")


def shown(log):
    """The look the City last said it painted, or None before its first."""
    lines = [l for l in log.splitlines() if "[CITY-LOOK] " in l and " painted" in l]
    if not lines:
        return None
    said = lines[-1].split("[CITY-LOOK] ", 1)[1].rsplit(" painted", 1)[0]
    return next((look for look, name in NAMES.items() if name == said), None)


def show(city, look):
    """Press D until the City paints `look`, at most once round the looks."""
    city.serial.wait(lambda t: shown(t) is not None, 2, 90, "the City's first [CITY-LOOK] line")
    for _ in range(len(LOOKS)):
        log = city.serial.text()
        if shown(log) == look:
            return
        seen = log.count("[CITY-LOOK] ")
        city.qmp.key("d", 1)
        what = f"the look after D, on the way to the {NAMES[look]} look"
        city.serial.wait(lambda t: t.count("[CITY-LOOK] ") > seen, 2, 90, what)
    if shown(city.serial.text()) != look:
        raise RuntimeError(f"the City never painted the {NAMES[look]} look")


def differ(a, b):
    """The share of sampled pixels that differ between two screendumps."""
    (wa, ha, pa), (wb, hb, pb) = (frame.read(a), frame.read(b))
    if (wa, ha) != (wb, hb):
        return 1.0
    seen = range(0, min(len(pa), len(pb)) - 2, 3 * STEP)
    return sum(pa[i:i + 3] != pb[i:i + 3] for i in seen) / max(1, len(seen))


def distinct(paths):
    """Fail when two looks' shots are the same picture but for the clock: a
    look switch that did not take."""
    data = {p: open(p, "rb").read() for p in paths}
    for i, a in enumerate(paths):
        for b in paths[i + 1:]:
            share = differ(data[a], data[b])
            if share < DIFFER:
                raise RuntimeError(f"{a} and {b} differ over {share:.1%}: the look did not change")


def run_shots(args):
    with City(args) as city:
        time.sleep(args.warm)
        shots = names(args.out, args.size)
        for look, path in zip(LOOKS, shots):
            show(city, look)
            time.sleep(2)
            city.qmp.cmd("screendump", {"filename": path, "format": "png"})
            judge(path)
        distinct(shots)
        out = {"size": args.size, "shots": shots}
        return city.keep(out, "[CITY-")
