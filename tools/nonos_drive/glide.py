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

"""The pointer moved along an arc: glide:X,Y[,W,H][:MS] goes from
where the pointer last was to pixel (X, Y) of a W x H grid (1920x1080
unless given), whatever size the guest is drawn at, over MS milliseconds
(by the distance unless given), 120 events a second, on a gentle arc, fast in the middle and
slow at both ends (a minimum-jerk profile), then rests
an instant before the next step. A long reach goes a little past its point
and comes back to it, as a hand does (reach()). abs:X,Y still jumps. The path is worked
out from its ends alone, so a drive films the same way every time; the
steps are still sent by the drive."""

import math
import time

RATE = 120
BEND = 0.08
SHORTEST_MS = 180
# A reach longer than OVERSHOOT_FROM pixels goes past its point by
# OVERSHOOT_PART of its length, at most OVERSHOOT_MAX, then settles back over
# the last SETTLE_PART of its time.
OVERSHOOT_FROM = 300
OVERSHOOT_PART = 0.025
OVERSHOOT_MAX = 12
SETTLE_PART = 0.18


def ease(t):
    """Minimum jerk: position at time t of 0..1, no jolt at either end."""
    return t * t * t * (10 - 15 * t + 6 * t * t)


def path(start, end, ms):
    """The points of a glide from `start` to `end` in `ms` milliseconds,
    `end` last: a quadratic curve bowed BEND of its length to one side."""
    (x0, y0), (x1, y1) = start, end
    dx, dy = x1 - x0, y1 - y0
    cx, cy = (x0 + x1) / 2 - dy * BEND, (y0 + y1) / 2 + dx * BEND
    n = max(1, round(ms * RATE / 1000))
    points = []
    for i in range(1, n + 1):
        t = ease(i / n)
        u = 1 - t
        points.append((round(u * u * x0 + 2 * u * t * cx + t * t * x1),
                       round(u * u * y0 + 2 * u * t * cy + t * t * y1)))
    return points


def reach(start, end, ms):
    """The points of a glide as a hand makes it: as path(), and for a long reach
    past `end` along the way it came, then back to `end`, `end` last, in as
    many points as path() takes."""
    n = max(1, round(ms * RATE / 1000))
    length = math.dist(start, end)
    if length <= OVERSHOOT_FROM or n < 6:
        return path(start, end, ms)
    by = min(OVERSHOOT_MAX, length * OVERSHOOT_PART)
    (x0, y0), (x1, y1) = start, end
    past = (round(x1 + (x1 - x0) / length * by), round(y1 + (y1 - y0) / length * by))
    back = max(2, round(n * SETTLE_PART))
    out = path(start, past, (n - back) * 1000 / RATE)[: n - back]
    return out + path(past, end, back * 1000 / RATE)[:back]


def duration(start, end):
    """The move time for the distance (Fitts law): longer reaches take longer,
    each at least SHORTEST_MS."""
    return max(SHORTEST_MS, round(160 + 110 * math.log2(1 + math.dist(start, end) / 40)))


def glide(q, arg, smooth, send):
    """The abs: or glide: step: the pointer to X,Y[,W,H] of `arg`, at once
    or by a path, through send(q, x, y, *grid); its place is kept on q. A
    glide from no known place, or to another grid, jumps."""
    point, _, ms = arg.partition(":")
    numbers = tuple(int(v) for v in point.split(","))
    if len(numbers) not in (2, 4) or (ms and not smooth):
        raise ValueError(f"nonos-drive: a pointer step is X,Y[,W,H], not {arg!r}")
    end, grid = numbers[:2], numbers[2:]
    start, was = getattr(q, "pointer", (None, None))
    if smooth and start is not None and was == grid:
        for x, y in reach(start, end, int(ms) if ms else duration(start, end)):
            send(q, x, y, *grid)
            time.sleep(1 / RATE)
    else:
        send(q, *end, *grid)
    q.pointer = (end, grid)
    time.sleep(0.1)
