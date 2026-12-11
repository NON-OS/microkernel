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
recorded log, one screendump of each look, D stepping between them. The
key line on each shot names the look it shows."""

import os
import time

from nonos_selftest import frame

from .run import City

LOOKS = ("model", "neon", "blueprint")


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


def run_shots(args):
    with City(args) as city:
        time.sleep(args.warm)
        shots = names(args.out, args.size)
        for i, path in enumerate(shots):
            if i:
                city.qmp.key("d", 4)
            city.qmp.cmd("screendump", {"filename": path, "format": "png"})
            judge(path)
        out = {"size": args.size, "shots": shots}
        return city.keep(out, "[CITY-FT]")
