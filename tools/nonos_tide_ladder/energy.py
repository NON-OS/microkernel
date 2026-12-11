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
"""The energy of the host over the timed runs of the ladder (R5), from the CPU
packages' RAPL counters under /sys/class/powercap (Intel, and AMD Zen
since Linux 5.11). Each package counter is read with its wrap range, so a
counter that wraps between two reads is still counted. A host whose
counters are absent or unreadable (energy_uj is root to read) yields no
figure, never a guessed one."""

import json
import os
import re
import threading
import time

POWERCAP = "/sys/class/powercap"
TOP = re.compile(r"^intel-rapl:\d+$")


def packages(root=POWERCAP):
    """[(energy_uj path, max_energy_range_uj)] of each CPU package."""
    if not os.path.isdir(root):
        return []
    out = []
    for d in sorted(os.listdir(root)):
        base = os.path.join(root, d)
        try:
            name = open(os.path.join(base, "name")).read().strip()
            wrap = int(open(os.path.join(base, "max_energy_range_uj")).read())
        except (OSError, ValueError):
            continue
        if TOP.match(d) and name.startswith("package"):
            out.append((os.path.join(base, "energy_uj"), wrap))
    return out


def read(pkgs):
    """Each package counter, or None when any cannot be read."""
    try:
        return [int(open(p).read()) for p, _ in pkgs]
    except (OSError, ValueError):
        return None


def joules(pkgs, a, b):
    """Joules between two reads, the wrap of each package undone."""
    return sum((y - x) % w for (_, w), x, y in zip(pkgs, a, b)) / 1e6


class Watch(threading.Thread):
    """Samples the counters and stamps each new line of `serial` with the
    the monotonic time of the host, every `period` seconds, until stopped."""

    def __init__(self, serial, pkgs, period=0.5):
        super().__init__(daemon=True)
        self.serial, self.pkgs, self.period = serial, pkgs, period
        self.samples, self.lines, self.done = [], [], threading.Event()

    def run(self):
        seen = 0
        while True:
            now, got = time.monotonic(), read(self.pkgs)
            if got is not None:
                self.samples.append((now, got))
            if os.path.exists(self.serial):
                text = open(self.serial, errors="replace").read()
                self.lines += [(now, l) for l in text[seen:].splitlines() if l]
                seen = len(text)
            if self.done.wait(self.period):
                return

    def stop(self):
        self.done.set()
        self.join()


def watts(samples, pkgs, t0, t1):
    """Mean watts over the samples nearest t0 and t1, or None."""
    inside = [s for s in samples if t0 <= s[0] <= t1]
    if len(inside) < 2 or inside[-1][0] <= inside[0][0]:
        return None
    (a_t, a), (b_t, b) = inside[0], inside[-1]
    return joules(pkgs, a, b) / (b_t - a_t)


def per_run(watch, pattern):
    """{"class tier": watts} for each line `pattern` matches, over the time
    from the line of the gate before it to its own: one timed run. The stats
    lines written each second between them do not end a window."""
    out, last = {}, None
    for t, line in watch.lines:
        m = pattern.search(line)
        if m and last is not None:
            w = watts(watch.samples, watch.pkgs, last, t)
            if w is not None:
                out[f"{m[1]} {m[2]}"] = round(w, 1)
        if "[TIDE-GATE]" in line or "[TIDE-SPEED]" in line:
            last = t
    return out


def keep(path, found):
    with open(path, "w") as f:
        json.dump(found, f)


def kept(path):
    try:
        return json.load(open(path))
    except (OSError, ValueError):
        return {}
