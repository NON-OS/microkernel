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
"""The power cuts. Each boots the installed disk, waits for the last
network figure of the probe, waits a random part of the time the probe
takes to stream and read its file, then ends QEMU, which boot.boot of
nonos_records always does with SIGKILL to its process group: the guest
gets no chance to flush. The kill drops only what QEMU had not yet written
to the image file, since the host keeps the rest, so a cut here is a crash
of the machine, not a drive losing its write cache; the host tests of
userland/blockfs_cut_proofs cover that loss. The boot after each cut is
judged (judge.why_not_whole)."""

import random
import time

from nonos_records.boot import INSTALLED, boot

from nonos_cut_boot import judge


def uncut(out, timeout):
    """One boot of the installed disk with no cut: whether the volume is
    whole, and how long the probe took to stream its file."""
    text = boot(INSTALLED, out / "uncut.serial.log", timeout)
    return judge.why_not_whole(text), judge.write_seconds(text)


def window(write_s):
    """The span a cut is drawn from: twice the time the stream took, so cuts
    fall in the stream and in the read after it, while its file is open."""
    return 2.0 * write_s


def one(i, out, timeout, span, rng):
    """Cut `i` and the boot after it: when the cut fell and what the next
    boot found."""
    delay = rng.uniform(0.0, span)
    cut = boot(INSTALLED, out / f"cut{i:03}.serial.log", timeout, until=judge.BEFORE_DISK,
               act=lambda _log: time.sleep(delay))
    reached = judge.BEFORE_DISK in cut
    text = boot(INSTALLED, out / f"after{i:03}.serial.log", timeout)
    return {"cut": i, "seconds_after_network_figure": round(delay, 3),
            "cut_reached_the_disk_figures": reached, "why_not_whole": judge.why_not_whole(text)}


def run(cuts, out, timeout, seed, span):
    """Every cut in turn, with the draws seeded so a run can be repeated."""
    rng = random.Random(seed)
    return [one(i, out, timeout, span, rng) for i in range(cuts)]
