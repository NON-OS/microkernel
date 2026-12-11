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


def session_rss(sid, page=os.sysconf("SC_PAGE_SIZE")):
    """Bytes resident in every process of session `sid`."""
    total = 0
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        try:
            with open(f"/proc/{pid}/stat") as f:
                fields = f.read().rsplit(")", 1)[1].split()
            if int(fields[3]) != sid:
                continue
            with open(f"/proc/{pid}/statm") as f:
                total += int(f.read().split()[1]) * page
        except (OSError, IndexError, ValueError):
            continue
    return total


def run(cmd, cwd=None, env=None, cores=None, mem_cap=None, every=0.2, rss=session_rss):
    """{seconds, peak_bytes, returncode, over_memory, sample_seconds}."""

    def start():
        os.setsid()
        if cores:
            os.sched_setaffinity(0, set(range(cores)))

    begun = time.monotonic()
    child = subprocess.Popen(cmd, cwd=cwd, env=env, preexec_fn=start)
    peak, over = 0, False
    while child.poll() is None:
        peak = max(peak, rss(child.pid))
        if mem_cap and peak > mem_cap:
            over = True
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            break
        time.sleep(every)
    return {
        "seconds": round(time.monotonic() - begun, 1),
        "peak_bytes": peak,
        "returncode": child.returncode,
        "over_memory": over,
        "sample_seconds": every,
    }
