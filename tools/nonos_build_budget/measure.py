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
"""One command measured as a small machine would run it: on `cores` CPUs
only, its wall time and the peak resident memory of its whole process tree,
stopped when that passes `mem_cap` bytes, as such a machine would run out.

The tree is the session of the command: it is started in a session of its own,
and every process whose session is that one is counted, however deep, which
nix and the children of the cargo are. Memory is sampled every `every` seconds, so
a peak shorter than that can be missed; the record says the interval."""

import os
import signal
import subprocess
import time

from . import tree


def run(cmd, cwd=None, env=None, cores=None, mem_cap=None, every=0.2, rss=tree.tree_rss, disk=()):
    """{seconds, peak_bytes, disk_bytes, returncode, over_memory, sample_seconds}:
    disk_bytes is the most the filesystems holding `disk` grew by."""

    def start():
        os.setsid()
        if cores:
            os.sched_setaffinity(0, set(range(cores)))

    begun, base = time.monotonic(), tree.used(disk)
    child = subprocess.Popen(cmd, cwd=cwd, env=env, preexec_fn=start)
    peak, grew, over = 0, 0, False
    while child.poll() is None:
        peak = max(peak, rss(child.pid))
        grew = max(grew, tree.used(disk) - base)
        if mem_cap and peak > mem_cap:
            over = True
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            break
        time.sleep(every)
    return {
        "seconds": round(time.monotonic() - begun, 1),
        "peak_bytes": peak,
        "disk_bytes": max(grew, tree.used(disk) - base),
        "returncode": child.returncode,
        "over_memory": over,
        "sample_seconds": every,
    }
