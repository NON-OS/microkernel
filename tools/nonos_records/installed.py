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
"""The installed disk the storage figures are taken on: made by walking the
installer on a records boot, or kept from an earlier run, then booted alone
(boot.INSTALLED).

nonos-qemu keeps the disk at target/qemu/install-target.img and the TPM its
volume key is sealed to under target/qemu/swtpm; a live boot touches
neither, so a disk an earlier run made is used again unless --reinstall."""

import re

from nonos_records import drive
from nonos_records.boot import ROOT, boot, install

DISK = ROOT / "target/qemu/install-target.img"
TAG = "[INSTALL] "
DONE = re.compile(r"\[INSTALL\] done: wrote (\d+) B in (\d+) ms, verified (\d+) B in (\d+) ms")
# The first line of Setup: the walk starts from it (drive.INSTALL).
SPAWNED = "[SETUP-WIZARD] capsule spawned"


def said(text):
    """The end of the installer as it said it (userland/capsule_install/src/install/
    job/finish.rs): its line, whether it is `done`, and, when it is, the
    bytes and the times."""
    for raw in text.splitlines():
        at = raw.find(TAG)
        if at < 0:
            continue
        line = raw[at:].rstrip()
        m = DONE.match(line)
        if m:
            wrote, write_ms, verified, verify_ms = map(int, m.groups())
            return {"line": line, "done": True, "wrote_bytes": wrote, "write_ms": write_ms,
                    "verified_bytes": verified, "verify_ms": verify_ms}
        if line.startswith(("[INSTALL] failed", "[INSTALL] cannot")):
            return {"line": line, "done": False}
    return {"line": None, "done": False}


def made(image, out, timeout, reinstall):
    """None when the disk an earlier run made is used again; else what this
    the install of the run said (said()), the disk made new."""
    if DISK.is_file() and not reinstall:
        return None
    # nonos-qemu makes a blank target only where there is none.
    DISK.unlink(missing_ok=True)
    text = boot(install(image), out / "install.serial.log", timeout + 7200, until=SPAWNED,
                act=drive.installer)
    return said(text)
