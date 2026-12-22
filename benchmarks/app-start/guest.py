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
"""The GNOME OS guest of CMP-APP: the pinned install image booted under
UEFI with the machine, accelerator, CPU model, memory and CPUs of the
other guests, a USB tablet for clicks, and QMP to read its screen and send
it input. explore.py and run.py boot it the same way."""

import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "tools"))

from nonos_qemu import machine  # noqa: E402
from screen import qmp  # noqa: E402

import steps  # noqa: E402

ISO = "gnome_os_51.2-x86_64.iso"
# The firmware nix run .#qemu names, else where distributions put it.
CODE = ("/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_CODE.fd")
VARS = ("/usr/share/OVMF/OVMF_VARS_4M.fd", "/usr/share/OVMF/OVMF_VARS.fd")


def firmware():
    code = os.environ.get("OVMF") or next((p for p in CODE if os.path.exists(p)), None)
    store = os.environ.get("OVMF_VARS") or next((p for p in VARS if os.path.exists(p)), None)
    if not code or not store:
        raise FileNotFoundError("no OVMF: run in the flake shell, or install the ovmf package")
    return code, store


def boot(qemu, pins, out):
    """The guest started with its state in OUT; (process, QMP socket path)."""
    code, store = firmware()
    shutil.copyfile(store, os.path.join(out, "vars.fd"))
    sock = os.path.join(out, "qmp.sock")
    argv = [qemu, "-machine", "q35", "-m", "4G", "-smp", "4", *machine.accel(),
            *machine.firmware(code, os.path.join(out, "vars.fd")), "-cdrom", os.path.join(pins, ISO),
            "-vga", "virtio", "-display", "none", "-qmp", f"unix:{sock},server,nowait",
            "-serial", f"file:{out}/serial.log", "-device", "qemu-xhci", "-device", "usb-tablet"]
    with open(os.path.join(out, "qemu.log"), "w") as log:
        return subprocess.Popen(argv, stdout=log, stderr=subprocess.STDOUT), sock


def stop(p, sock):
    p.kill()
    p.wait()
    # A socket left in the output tree breaks any later copy of it into
    # a store, which refuses sockets.
    if os.path.exists(sock):
        os.remove(sock)


class Guest:
    """The running guest as the walk sees it: its screen, its input, a clock."""

    def __init__(self, sock, out):
        self.sock, self.dump = sock, os.path.join(out, "frame.ppm")

    def frame(self):
        qmp(self.sock, "screendump", filename=self.dump)
        with open(self.dump, "rb") as f:
            return f.read()

    def send(self, act, dims):
        steps.send(self.sock, act, dims)

    now = staticmethod(time.monotonic)
    sleep = staticmethod(time.sleep)
