# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""How many crates may test at once and in how much memory, read from the
machine: the cores this process may use and the memory free now, each
under the limit of the control group it runs in. NONOS_PROOFS_JOBS sets the
jobs by hand."""

import math
import os
from pathlib import Path

CGROUP = Path("/sys/fs/cgroup")
# What the cargo build beside the tests may take, per job it runs.
BUILD_PER_JOB = 1 << 30


def _read(path):
    try:
        return Path(path).read_text().split()
    except OSError:
        return []


def cores(cgroup=CGROUP):
    try:
        n = len(os.sched_getaffinity(0))
    except AttributeError:
        n = os.cpu_count() or 1
    quota = _read(cgroup / "cpu.max")
    if len(quota) == 2 and quota[0] != "max":
        n = min(n, max(1, math.ceil(int(quota[0]) / int(quota[1]))))
    return n


def memory(meminfo="/proc/meminfo", cgroup=CGROUP):
    """Bytes free now, or None when the machine does not say."""
    free = None
    try:
        for line in Path(meminfo).read_text().splitlines():
            if line.startswith("MemAvailable:"):
                free = int(line.split()[1]) * 1024
    except OSError:
        pass
    if free is None:
        try:
            free = os.sysconf("SC_AVPHYS_PAGES") * os.sysconf("SC_PAGE_SIZE")
        except (ValueError, OSError, AttributeError):
            pass
    limit, used = _read(cgroup / "memory.max"), _read(cgroup / "memory.current")
    if limit and used and limit[0] != "max":
        room = int(limit[0]) - int(used[0])
        free = room if free is None else min(free, room)
    return free


def budget(env=os.environ):
    """(jobs, bytes the tests may hold at once). With no reading of memory,
    the tests get one job's worth each and run one at a time when unsure."""
    jobs = int(env.get("NONOS_PROOFS_JOBS") or 0) or cores()
    free = memory()
    if free is None:
        return jobs, 0
    return jobs, max(free - BUILD_PER_JOB * jobs, 0)
