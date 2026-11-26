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

"""A `goto:` step: walk the Terminal's figure to a point on the ground by
the position the world logs with every key, not by keys chosen up front.
On a busy guest a key's let-go can come seconds late, so a route of fixed
pulses ends somewhere else each run; steering from where the figure is
says each pulse which way is still left to go."""

import math
import re
import time

# The ground direction of each walking key: screen right is (1, -1), screen
# up (-1, -1), as nonos_scene's `Renderer::walk` maps them.
KEYS = {"d": (1.0, -1.0), "w": (-1.0, -1.0), "a": (-1.0, 1.0), "s": (1.0, 1.0)}

AT = re.compile(r"^\[WORLD\] .* at x (-?\d+\.\d+), z (-?\d+\.\d+)$")

# Walking speed in world units a second (nonos_scene's actor::SPEED).
SPEED = 2.4


def where(serial):
    """The figure's last logged position, or None before any."""
    with open(serial, errors="replace") as f:
        for line in reversed(f.read().splitlines()):
            m = AT.match(line.strip())
            if m:
                return float(m.group(1)), float(m.group(2))
    return None


def ranked(dx, dz):
    """The walking keys, best first, for a way still to go of (dx, dz)."""
    return sorted(KEYS, key=lambda k: -(KEYS[k][0] * dx + KEYS[k][1] * dz))


def last_near(serial):
    with open(serial, errors="replace") as f:
        near = [l for l in f.read().splitlines() if l.startswith("[WORLD] near")]
    return near[-1] if near else ""


def goto(q, serial, target, text, secs):
    """Pulse the key that heads most toward `target` until the last place
    the figure came near is TEXT and it is still there a moment later, or
    `secs` pass. A pulse is shorter as the way left shrinks, and a figure
    that a pulse did not move tries the next best key, to slide off what
    stands in its way."""
    end, stuck, was = time.time() + secs, 0, None
    while time.time() < end:
        at = where(serial)
        if text in last_near(serial):
            time.sleep(1.5)
            if text in last_near(serial):
                return True
            continue
        if at is None:
            q.key("d", hold_ms=100)
            time.sleep(0.4)
            continue
        dx, dz = target[0] - at[0], target[1] - at[1]
        stuck = stuck + 1 if at == was else 0
        was = at
        key = ranked(dx, dz)[min(stuck // 2, 1)]
        ms = int(min(200, max(60, math.hypot(dx, dz) / SPEED * 1000 * 0.5)))
        q.key(key, hold_ms=ms)
        time.sleep(0.4)
    return False
