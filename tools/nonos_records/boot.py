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
"""One records boot under nix run .#qemu, and the flags each kind takes.

Every boot has the same machine: headless, 4 CPUs, 4 GiB, the network on.
A live boot starts a fresh data disk from the image. The install boot adds
a software TPM and the blank NVMe target. A boot of the installed disk
takes that disk alone, on virtio-blk (the target=virtio-blk lane), with the
TPM the install sealed its volume key to, so never --fresh, which would
start a new TPM and leave the volume closed."""

import os
import signal
import subprocess
import time
from pathlib import Path

from nonos_records import parse

ROOT = Path(__file__).resolve().parent.parent.parent
QMP = ROOT / "target/qemu/qmp.sock"
MACHINE = ["--headless", "--smp", "4", "--mem", "4G"]


def live(image):
    return [*MACHINE, "--fresh", "--image", str(image)]


def install(image):
    return [*live(image), "--tpm", "--install-target"]


INSTALLED = [*MACHINE, "--tpm", "--installed", "--lane", "target=virtio-blk"]

INSTALL = """nonos-records install: the install figure is the installer's own line:
  [INSTALL] done: wrote <bytes> B in <ms> ms, verified <bytes> B in <ms> ms
or [INSTALL] failed after <ms> ms: <why>, which goes out through MkDebug, so
the image must grant the installer Debug, as a development image does.
  tools/nonos-records --installed --reinstall
walks setup and the installer's screens by keys to a blank disk and keeps the
line in records.json (installed.install). By hand:
  make dev-image && make dev-boot QEMU_ARGS=--install-target FRESH=1
and read target/qemu/serial.log for it."""


def boot(args, log, timeout, until=parse.DONE, act=None):
    """One boot with nonos-qemu `args`; its serial text once `until` came
    and `act(log)`, if given, returned, or once the time ran out."""
    log.unlink(missing_ok=True)
    QMP.unlink(missing_ok=True)
    cmd = ["nix", "run", ".#qemu", "--", *args, "--serial", str(log)]
    with open(log.with_suffix(".qemu.log"), "w") as out:
        proc = subprocess.Popen(cmd, cwd=ROOT, stdout=out, stderr=subprocess.STDOUT,
                                start_new_session=True)
    end, text = time.monotonic() + timeout, ""
    while time.monotonic() < end and proc.poll() is None:
        text = log.read_text(errors="replace") if log.exists() else ""
        if until in text:
            if act is not None:
                act(log)
            break
        time.sleep(1)
    # The machine is QEMU under nix run: its whole session goes, by its own group.
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    proc.wait()
    return log.read_text(errors="replace") if log.exists() else text
