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
"""Key to frame: how long after QEMU presses a key the pixels of one screen
box change, timed from the host. The box is where a typed character
lands, so the change is the terminal drawing it. Keys alternate a letter
and backspace, so the cursor stays put and every key changes the box.

A frame is read by QMP screendump in the binary PPM form, the fastest QEMU
writes. The time one dump takes is the resolution: a change is seen at
the end of the first dump that shows it, so a figure finer than that is
not claimed, and the line says what the resolution was. Before any key
the box is watched with no input, and a box that changes alone (a blinking
cursor) is counted on the line as noise, since it would be timed as a
draw."""

import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..", "..", "tools")))

from nonos_selftest.frame import read  # noqa: E402

KEYS = ("a", "backspace")
WARM, NOISE_SHOTS = 20, 20


def parse_box(text):
    """X,Y,W,H in pixels of the frame; ValueError on anything else."""
    parts = [int(p) for p in text.split(",")]
    if len(parts) != 4 or min(parts) < 0 or parts[2] == 0 or parts[3] == 0:
        raise ValueError(f"a box is X,Y,W,H with W and H above 0, not {text!r}")
    return tuple(parts)


def region(data, box):
    """The RGB bytes of `box` in a screendump; ValueError when the box does
    not lie inside the frame."""
    w, h, px = read(data)
    x, y, bw, bh = box
    if x + bw > w or y + bh > h:
        raise ValueError(f"box {box} lies outside the {w}x{h} frame")
    return b"".join(px[3 * (w * row + x):3 * (w * row + x + bw)] for row in range(y, y + bh))


def shot(q, path, box):
    """The box now, and the seconds the dump took."""
    t0 = time.perf_counter()
    q.cmd("screendump", filename=path)
    with open(path, "rb") as f:
        data = f.read()
    return region(data, box), time.perf_counter() - t0


def noise(q, path, box, gap=0.1):
    """How many of NOISE_SHOTS dumps, with no input, differ from the first."""
    first, _ = shot(q, path, box)
    changed = 0
    for _ in range(NOISE_SHOTS):
        time.sleep(gap)
        changed += shot(q, path, box)[0] != first
    return changed


def one(q, path, box, key, timeout):
    """(ms from key to changed box or None when it never changed, dump ms)."""
    base, _ = shot(q, path, box)
    t0, dumps = time.perf_counter(), []
    q.cmd("send-key", keys=[{"type": "qcode", "data": key}], **{"hold-time": 20})
    while time.perf_counter() - t0 < timeout:
        now, took = shot(q, path, box)
        dumps.append(took)
        if now != base:
            return (time.perf_counter() - t0) * 1000, dumps
    return None, dumps


def spread(v):
    """Median and 90th percentile by the index rule the kernel latency
    figures use (benchmarks/kernel-latency/src/stats.rs)."""
    v = sorted(v)
    return (v[len(v) // 2], v[len(v) * 9 // 10]) if v else (0.0, 0.0)


def measure(q, path, box, keys=200, timeout=2.0, gap=0.1):
    """The line for `keys` timed keys after WARM untimed ones."""
    quiet = noise(q, path, box, gap)
    lat, dumps, missed = [], [], 0
    for i in range(WARM + keys):
        ms, took = one(q, path, box, KEYS[i % 2], timeout)
        time.sleep(gap)
        if i < WARM:
            continue
        dumps += took
        if ms is None:
            missed += 1
        else:
            lat.append(ms)
    p50, p90 = spread(lat)
    res = spread([d * 1000 for d in dumps])[0]
    return (f"TERM latency key to frame: p50_ms={p50:.1f} p90_ms={p90:.1f} n={len(lat)} "
            f"missed={missed} resolution_ms={res:.1f} noise={quiet}/{NOISE_SHOTS}")
