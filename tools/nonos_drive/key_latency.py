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
# along with this program. If not, see <https:#www.gnu.org/licenses/>.

"""Key-to-screen time, as tools/nonos-key-latency measures it from outside
the machine: a key the desktop shell answers over any window (Super+Space,
which brings the launcher up and takes it down, server/input/chords.rs) is
pressed, and the time to the first screen QEMU dumps that is none of the
screens the idle desktop showed (its cursor blinks, so it shows more than
one) is the key's time. The rest is the plan of the run: the walk to the
console in the kept mode, and the writes that keep a big file each.

Pure, so test_key_latency.py holds it; the tool does the dumping."""

import hashlib

# Setup's mode screen; End takes the kept mode on it, as
# tools/nonos_zero_state/steps/keep-kept-a.steps does.
MODE = "then:[SETUP] screen 6 of 14: mode:300"
# The chord the shell answers over every window, as QEMU names its keys.
CHORD = ("meta_l", "spc")
# What the machine says of a keep: the kernel's store write landed, and vfs
# found no room (capsule_vfs server/handlers/full_said.rs).
LANDED = "[STORE-WR] ok"
FULL = "[VFS] the disk is full"


def kept(steps):
    """The walk `steps`, setup's mode answered with the kept mode."""
    steps = list(steps)
    if MODE not in steps:
        raise ValueError(f"the walk never reaches {MODE!r}")
    at = steps.index(MODE) + 1
    return steps[:at] + ["key:end"] + steps[at:]


def digest(frame):
    return hashlib.sha256(frame).hexdigest()


def first_new(seen, frames):
    """The index of the first of `frames` (bytes) that is none of `seen`
    (digests), or None."""
    for i, frame in enumerate(frames):
        if digest(frame) not in seen:
            return i
    return None


def percentile(values, p):
    """The nearest-rank `p`th percentile of `values`; None for none."""
    if not values:
        return None
    ordered = sorted(values)
    rank = max(1, -(-len(ordered) * p // 100))
    return ordered[int(rank) - 1]


def summary(times_ms, missed):
    """What a phase came to: its keys answered, their median, 95th
    percentile and longest time, and the keys that brought no new screen in
    the time allowed."""
    return {"n": len(times_ms), "p50": percentile(times_ms, 50), "p95": percentile(times_ms, 95),
            "max": max(times_ms) if times_ms else None, "missed": missed}


def said(name, s):
    """One line of the report for phase `name`."""
    if not s["n"]:
        return f"{name}: no key brought a new screen ({s['missed']} missed)"
    return (f"{name}: {s['n']} keys, median {s['p50']:.0f} ms, 95th {s['p95']:.0f} ms, "
            f"longest {s['max']:.0f} ms, {s['missed']} brought no new screen")


def write_steps(i, lines):
    """The console steps that write a file of `lines` numbered lines and
    keep it, the `i`th of the run: one big store write."""
    return [f"type:seq 1 {lines} > /docs/w{i}", "key:ret", "wait:5",
            f"type:nox keep /docs/w{i}", "key:ret"]
