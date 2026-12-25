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

"""disk_rate: the machines tools/nonos-disk-rate boots, and the reading of
the line vfs says once it has read the store at boot.

Each machine is one disk under the store, on its own bus, at a CPU count:
virtio-blk (the default data disk), NVMe and SATA on AHCI (the data= lanes
of nonos-qemu), each on 1 CPU and on 8.
"""

import re

DISKS = {
    "virtio-blk": [],
    "nvme": ["--lane", "data=nvme"],
    "ahci": ["--lane", "data=ahci"],
}
CPUS = (1, 8)

LINE = re.compile(r"\[VFSD\] store read at boot: (\d+) KiB in (\d+) requests, "
                  r"(?:(\d+) ms reading, (\d+) KiB/s|too quick to time)")


# What a timed read adds to the line (capsule_vfs blk/load/rate.rs).
SPLIT = re.compile(r"; a request (\d+) us in the kernel and driver \(longest (\d+) us, (\d+) over "
                   r"0\.5 ms\), (\d+) us in vfs")


def split(lines):
    """(us in the kernel and driver, longest us, requests over 0.5 ms, us in
    vfs), a request, from the last store-read line; None when the line has
    no timing (a counter vfs could not read) or there is no line."""
    found = None
    for line in lines:
        if LINE.search(line):
            m = SPLIT.search(line)
            found = tuple(int(g) for g in m.groups()) if m else None
    return found


def machines(disks=tuple(DISKS), cpus=CPUS):
    """[(disk, cpus, nonos-qemu arguments)] in the order they are booted."""
    return [(d, n, ["--smp", str(n), *DISKS[d]]) for d in disks for n in cpus]


def read_rate(lines):
    """(KiB, requests, ms, KiB/s) from the last store-read line, ms and
    KiB/s None for a read too quick to time; None when no line was said."""
    found = None
    for line in lines:
        m = LINE.search(line)
        if m:
            kib, req, ms, rate = m.groups()
            found = (int(kib), int(req), None if ms is None else int(ms),
                     None if rate is None else int(rate))
    return found


def table(results):
    """The rates as rows of text: disk, then KiB/s for each CPU count."""
    head = "disk        " + "".join(f"{n} CPU{'s' if n > 1 else ''}".rjust(14) for n in CPUS)
    rows = [head]
    for disk in DISKS:
        cells = []
        for n in CPUS:
            r = results.get((disk, n))
            if r is None:
                cells.append("not read")
            elif r[3] is None:
                cells.append("too quick")
            else:
                cells.append(f"{r[3]} KiB/s")
        if any(c != "not read" for c in cells) or not results:
            rows.append(disk.ljust(12) + "".join(c.rjust(14) for c in cells))
    return rows
