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

"""The launcher run under watch. It is stopped early, with QEMU, when the
firmware says it has no boot option left: OVMF then waits at its menu for a
key, and the boot would only sit out its whole timeout. The serial log
already holds the lines of the firmware, which judge.py reads for the codes."""

import os
import signal
import subprocess
import tempfile
import time

# The boot manager of OVMF, once every boot option has failed.
NOTHING_LEFT = "BdsDxe: No bootable option or device was found."
STOPPED = "hwmatrix stopped the boot: the firmware has no boot option left"
POLL = 2.0
# Room for the firmware to finish writing before the stop.
SETTLE = 3.0


def serial_text(path):
    try:
        with open(path, "rb") as f:
            return f.read().decode(errors="replace")
    except FileNotFoundError:
        return ""


def stop(proc):
    """The launcher and QEMU together: they share the session the launcher
    was started in."""
    try:
        os.killpg(proc.pid, signal.SIGTERM)
        proc.wait(10)
    except ProcessLookupError:
        return
    except subprocess.TimeoutExpired:
        os.killpg(proc.pid, signal.SIGKILL)
        proc.wait()


def run(argv, cwd, env, serial, budget):
    """(rc, output). rc is None when the run was stopped here."""
    with tempfile.TemporaryFile("w+") as out:
        proc = subprocess.Popen(argv, cwd=cwd, env=env, stdout=out, stderr=subprocess.STDOUT,
                                text=True, start_new_session=True)
        deadline = time.monotonic() + budget
        rc, note = None, ""
        while True:
            rc = proc.poll()
            if rc is not None:
                break
            if NOTHING_LEFT in serial_text(serial):
                time.sleep(SETTLE)
                stop(proc)
                rc, note = None, STOPPED
                break
            if time.monotonic() >= deadline:
                stop(proc)
                rc, note = -1, "the launcher hung past its own timeout"
                break
            time.sleep(POLL)
        out.seek(0)
        return rc, out.read() + (f"\n{note}\n" if note else "")
