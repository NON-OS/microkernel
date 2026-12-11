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
"""Following a headless or shown boot on its serial console."""

import os
import re
import time


def watch(proc, serial, timeout, expect):
    """Waits for every pattern on the serial console. With none, a boot still running at the
    timeout passes; one that stopped did not, nor one whose capsules did not all spawn."""
    deadline = time.time() + timeout
    pending = [re.compile(p) for p in expect]
    while time.time() < deadline:
        time.sleep(2)
        text = open(serial, errors="replace").read() if os.path.exists(serial) else ""
        if "[INIT] capsule spawn incomplete" in text:
            return print("the serial console says [INIT] capsule spawn incomplete") or 1
        pending = [p for p in pending if not p.search(text)]
        if expect and not pending:
            return 0
        if proc.poll() is not None:
            return print(f"QEMU stopped (exit {proc.returncode}) before the boot finished") or 1
    if pending:
        print("not on the serial console after %ds: %s" % (timeout, ", ".join(p.pattern for p in pending)))
        return 1
    return 0
