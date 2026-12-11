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
"""One art direction, booted: the City opened over its recorded log, the
direction chosen with T until the City says it painted it ([CITY-THEME]),
then four judged screendumps, each look reached with D: the overview set
in type (the ASCII look), in the neon look and in the model look, and a
street-level frame. Each carries the spread of the
The last paints of City ([CITY-FRAMES])."""

import os
import time

from .run import City
from .shots import distinct, judge, show
from .showcase_lines import spread

DIRECTIONS = ("glacier", "neon-noir", "phosphor")
# Each shot: its name, the look it is in, and a key pressed after.
SHOTS = (
    ("overview-ascii", "ascii", None),
    ("overview-neon", "neon", None),
    ("overview-model", "model", None),
    ("street", "ascii", "e"),
)


def themed(log, key):
    """How many times the City said it painted direction `key`."""
    return log.count(f"[CITY-THEME] {key} painted")


def choose(city, key):
    """Press T until the City paints `key`, at most once round the list."""
    for _ in range(len(DIRECTIONS) + 1):
        if themed(city.serial.text(), key):
            return
        seen = city.serial.text()
        city.qmp.key("t", 1)
        city.serial.wait(lambda t: len(t) > len(seen) and "[CITY-THEME]" in t[len(seen):], 2, 90,
                         "the City's [CITY-THEME] line")
    if not themed(city.serial.text(), key):
        raise RuntimeError(f"the City never painted direction {key}")


def run_direction(args):
    if args.direction not in DIRECTIONS:
        raise ValueError(f"--direction is one of {', '.join(DIRECTIONS)}")
    out_dir = os.path.abspath(args.out)
    os.makedirs(out_dir, exist_ok=True)
    args.out = os.path.join(out_dir, f"{args.direction}-{args.size}.json")
    shots = []
    with City(args) as city:
        choose(city, args.direction)
        for name, look, key in SHOTS:
            before = city.serial.text()
            show(city, look)
            if key:
                city.qmp.key(key, 1)
            time.sleep(args.warm)
            path = os.path.join(out_dir, f"{args.direction}-{name}-{args.size}.png")
            city.qmp.cmd("screendump", {"filename": path, "format": "png"})
            judge(path)
            p50, p99 = spread(before, city.serial.text())
            shots.append({"shot": os.path.basename(path), "p50_ms": p50, "p99_ms": p99})
            print(f"[DIRECTION] {args.direction} {name} {args.size}: p50 {p50} p99 {p99}", flush=True)
        distinct([os.path.join(out_dir, s["shot"]) for s in shots])
        return city.keep({"direction": args.direction, "size": args.size, "shots": shots}, "[CITY-")
