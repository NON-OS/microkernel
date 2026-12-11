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
"""One records boot under nix run .#qemu, and what the install figure takes
today, which no tool drives yet."""

import os
import signal
import subprocess
import time
from pathlib import Path

from nonos_records import parse

ROOT = Path(__file__).resolve().parent.parent.parent

INSTALL = """nonos-records install: the installer is not driven from here yet; a person takes it:
  make boot-install
then installs to the blank NVMe disk on the installer's screens, and reads the
serial log (target/qemu/serial.log) for the installer's line:
  [INSTALL] done: wrote <bytes> B in <ms> ms, verified <bytes> B in <ms> ms
or [INSTALL] failed after <ms> ms: <why>. The line goes out through MkDebug, so
the image must grant the installer Debug, as a development image does:
  make dev-image && make dev-boot QEMU_ARGS=--install-target FRESH=1"""


def boot(image, log, timeout):
    """One fresh boot; its serial text once `done` came or the time ran out."""
    log.unlink(missing_ok=True)
    args = ["nix", "run", ".#qemu", "--", "--fresh", "--headless", "--smp", "4", "--mem", "4G",
            "--serial", str(log), "--image", str(image)]
    with open(log.with_suffix(".qemu.log"), "w") as out:
        proc = subprocess.Popen(args, cwd=ROOT, stdout=out, stderr=subprocess.STDOUT,
                                start_new_session=True)
    end, text = time.monotonic() + timeout, ""
    while time.monotonic() < end and proc.poll() is None:
        text = log.read_text(errors="replace") if log.exists() else ""
        if parse.DONE in text:
            break
        time.sleep(1)
    # The machine is QEMU under nix run: its whole session goes, by its own group.
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    proc.wait()
    return log.read_text(errors="replace") if log.exists() else text
