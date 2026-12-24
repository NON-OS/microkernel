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
"""Capture guest serial output until the gate settles or the deadline expires."""

import re
import subprocess
import threading
import time
from .cells import CELLS


SETTLE_SECS = 3.0

# edk2 switches the console mode with CSI sequences that land mid-line.
CSI = re.compile(r"\x1b\[[0-9;?=]*[A-Za-z]")

def boot(qemu, args, cell, deadline, log_path, settle=SETTLE_SECS, at_end=None):
    """Run QEMU until the cell is satisfied plus a settle, or the deadline.
    `at_end` is called before QEMU is stopped, while the guest still runs."""
    proc = subprocess.Popen([qemu, *args],
                            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT)
    lines = []
    reader = threading.Thread(target=lambda: lines.extend(
        CSI.sub("", raw.decode("utf-8", "replace")).rstrip("\r\n") for raw in proc.stdout),
        daemon=True)
    reader.start()
    done = CELLS[cell][1]
    started = time.monotonic()
    satisfied_at = None
    while time.monotonic() - started < deadline and proc.poll() is None:
        if satisfied_at is None and done(list(lines)):
            satisfied_at = time.monotonic()
        if satisfied_at is not None and time.monotonic() - satisfied_at >= settle:
            break
        time.sleep(0.2)
    if at_end is not None:
        at_end()
    proc.kill()
    proc.wait()
    reader.join(timeout=5)
    elapsed = time.monotonic() - started
    log_path.write_text("\n".join(lines) + "\n")
    return lines, elapsed, satisfied_at is not None
