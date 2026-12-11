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
"""`plan`: check a tier files against their pins and lay them on a disk."""

import os
import subprocess
import sys

from .pins import TOOLS, check
from .upstream import upstream

# 484 plain bytes per sealed 512-byte sector, one pointer block per 60, a margin.
PLAIN, FANOUT, SPARE = 484, 60, 65_536


def volume_sectors(sizes):
    data = sum(-(-s // PLAIN) for s in sizes)
    return data + data // (FANOUT - 1) + SPARE


def command(files, into, image, fresh, extra=()):
    """The nonos-data-plan.py call that lays `files` (name, size, digest),
    found in `into`, and the `extra` files beside them, on `image`. An extra
    file carries no pin here: the capsule that imports it names its digest,
    and the kernel holds it to that, as it holds every import."""
    sizes = [s for _, s, _ in files] + [os.path.getsize(x) for x in extra]
    cmd = [sys.executable, os.path.join(TOOLS, "nonos-data-plan.py"), image,
           "--volume-sectors", str(volume_sectors(sizes))]
    cmd += [x for n, _, _ in files for x in ("--import", os.path.join(into, n))]
    cmd += [x for e in extra for x in ("--import", e)]
    return cmd + (["--fresh"] if fresh else [])


def plan(files, into, image, fresh, extra=()):
    # Fetched under the names they are published by; the volume matches
    # each by its length and SHA-256, not its name.
    files = [(upstream(n), s, d) for n, s, d in files]
    for name, size, digest in files:
        if not check(os.path.join(into, name), size, digest):
            sys.exit(f"{name}: missing, or its length or SHA-256 differs from the pin")
    for e in extra:
        if not os.path.isfile(e):
            sys.exit(f"{e}: no such file")
    sys.exit(subprocess.call(command(files, into, image, fresh, extra)))
