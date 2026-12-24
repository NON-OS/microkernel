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

"""burst: a fast typist and a busy touchpad at once, as QMP input, and what
the guest says it dropped of it.

prelude_steps() is the walk every booted row shares, from power-on through
setup, the unlock and the Terminal to its console (the prelude of
nonos_test_image/rows.py, from the steps file the walk takes it from): the
test image waits in setup until it is answered by keys, so the burst starts
once that walk is done, at the console, as a row's body would.

schedule() makes the burst from a seed, so two images are driven the same:
key presses at `keys_per_s` (each a press and a release, held `dwell_s`),
pointer moves at `pointer_hz`, and a click every `click_every_s`. Then a
settle of slow moves and keys, so every run of drops a driver is in ends and
the driver says how many it lost (drop_run in the drivers: a run ends once
32 events in a row get through).

dropped() reads the serial log for the drivers' drop lines and adds up what
they say; a run said to begin and never said to end is counted apart, as at
least one lost.
"""

import random
import re

from nonos_test_image.rows import lines, split

# The steps file whose prelude is the walk of every booted row (rows.py).
PRELUDE = "userland/nonos_musl/test/libc-test.steps"

KEYS = "etaoinshrdlucmfwypvbgkjqxz"
SETTLE_EVENTS = 64
SETTLE_GAP_S = 0.05

# The driver's name opens its line, a word in brackets or `driver.x:` (a
# bracket of figures before it, a timestamp, is not one). What it dropped is
# the words before "gets through again" or "is being dropped": touchpad
# input, mouse input, pointer input, key presses, key and pointer input.
WHO = r"(\[[A-Za-z][^\]]*\]|driver\.\w+:) (?:[^;]*; )?"
ENDED = re.compile(WHO + r"(\w+(?: \w+)+?) gets? through again; (\d+) [\w ]*?were dropped")
BEGAN = re.compile(WHO + r"(\w+(?: \w+)+?) (?:is|are) being dropped")


def prelude_steps(text):
    """The prelude of the steps file `text`, as the walk splits it: every
    step up to its first Ctrl+` and the wait that follows."""
    return list(split(lines(text))[0])


def schedule(secs, keys_per_s=12.0, pointer_hz=125.0, click_every_s=2.0,
             dwell_s=0.06, seed=0):
    """[(seconds from the start, event)] in time order. An event is
    ("key", name, down), ("rel", dx, dy) or ("btn", down)."""
    rng = random.Random(seed)
    out = []
    t = 0.0
    while t < secs:
        name = rng.choice(KEYS)
        out.append((t, ("key", name, True)))
        out.append((t + dwell_s, ("key", name, False)))
        t += rng.expovariate(keys_per_s)
    step = 1.0 / pointer_hz
    n = int(secs * pointer_hz)
    for i in range(n):
        out.append((i * step, ("rel", rng.choice((-3, -2, 2, 3)), rng.choice((-2, -1, 1, 2)))))
    c = click_every_s
    while c < secs:
        out.append((c, ("btn", True)))
        out.append((c + dwell_s, ("btn", False)))
        c += click_every_s
    for i in range(SETTLE_EVENTS):
        at = secs + 0.5 + i * SETTLE_GAP_S
        out.append((at, ("rel", 1, 0)))
        out.append((at + SETTLE_GAP_S / 2, ("key", "shift", i % 2 == 0)))
    out.sort(key=lambda e: e[0])
    return out


def qmp_events(event):
    """The input-send-event list for one scheduled event."""
    kind = event[0]
    if kind == "key":
        return [{"type": "key", "data": {"down": event[2],
                                         "key": {"type": "qcode", "data": event[1]}}}]
    if kind == "rel":
        return [{"type": "rel", "data": {"axis": "x", "value": event[1]}},
                {"type": "rel", "data": {"axis": "y", "value": event[2]}}]
    return [{"type": "btn", "data": {"down": event[1], "button": "left"}}]


def dropped(lines):
    """{"driver what": (lost in runs that ended, runs that began and never
    ended)} from the serial log's lines: "[driver_ps2] mouse input"."""
    lost = {}
    open_runs = {}
    for line in lines:
        m = ENDED.search(line)
        if m:
            key = f"{m.group(1)} {m.group(2)}"
            lost[key] = lost.get(key, 0) + int(m.group(3))
            open_runs[key] = 0
            continue
        m = BEGAN.search(line)
        if m:
            key = f"{m.group(1)} {m.group(2)}"
            open_runs[key] = 1
            lost.setdefault(key, 0)
    return {key: (n, open_runs.get(key, 0)) for key, n in lost.items()}
