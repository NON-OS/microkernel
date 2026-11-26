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

# The direction each walking key moves the figure along the yard, as
# nonos_scene's `Renderer::walk` maps them: the world is seen from the
# side, so only Left and Right (A and D) walk.
KEYS = {"d": (1.0, 0.0), "a": (-1.0, 0.0)}

AT = re.compile(r"^\[WORLD\] .* at x (-?\d+\.\d+), z (-?\d+\.\d+)$")

# Walking speed in cells a second (nonos_scene's walk::SPEED).
SPEED = 16.0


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
    `secs` pass. A pulse is shorter as the way left shrinks."""
    end = time.time() + secs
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
        key = ranked(dx, dz)[0]
        ms = int(min(200, max(60, math.hypot(dx, dz) / SPEED * 1000 * 0.5)))
        q.key(key, hold_ms=ms)
        time.sleep(0.4)
    return False
