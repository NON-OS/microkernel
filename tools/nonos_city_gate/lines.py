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
"""Reading the City [CITY-FT] serial lines and the result of the gate from two
of them. Pure: no QEMU, no clock."""

import re

LINE = re.compile(r"\[CITY-FT\][^\n]*frames=(\d+) total_ms=(\d+) paint_fps=\S+ at (\d+x\d+)")


def readings(log):
    """Every [CITY-FT] line in `log` as (paints so far, ms painting, window)."""
    return [(int(p), int(ms), win) for p, ms, win in LINE.findall(log)]


def result(size, first, last, wall_s):
    """The gate figures between two readings taken `wall_s` seconds apart:
    paints, ms spent painting, the paint rate (paints over painting time) and
    the shown rate (paints over the wall time between the readings)."""
    paints, ms = last[0] - first[0], last[1] - first[1]
    if paints <= 0 or ms <= 0 or wall_s <= 0:
        raise ValueError("no paints between the two readings")
    if first[2] != last[2]:
        raise ValueError(f"the window changed size: {first[2]} then {last[2]}")
    return {
        "size": size,
        "window": last[2],
        "paints": paints,
        "ms": ms,
        "per_second": round(paints * 1000 / ms, 1),
        "wall_s": round(wall_s, 1),
        "shown_per_second": round(paints / wall_s, 1),
        "from": list(first[:2]),
        "to": list(last[:2]),
    }
