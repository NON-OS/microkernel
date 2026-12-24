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
"""The desktop with no device but the framebuffer its firmware left: the
machine, the lines it must print and the picture it must show."""

import sys
import tempfile
from pathlib import Path

from .core import STOP, judge_core
from .firmware_checks import USER_DONE, USER_MARKERS, USER_NEVER
from .qemu_args import CONFINED

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
from nonos_selftest import frame, qmp  # noqa: E402

ON_FRAMEBUFFER = "[DISPLAY] on GOP framebuffer "
# The boot splash leaves once the shell answers, or after a wait without it:
# only the first says so.
DESKTOP_UP = ": the desktop is up"
# Anything that ends the run: the desktop, a splash that gave up, a stop.
ENDS = ("[SPLASH] stepped aside", STOP, "[FATAL]", "[TRAP]")
# From the splash leaving to a frame of the desktop, on emulated cores.
SETTLE_SECS = 30.0


def desktop_args(esp, firmware, varstore, sock):
    """edk2 booting the ESP from a virtio SCSI disk, for which this kernel has
    no driver, with ramfb: past the loader there is a framebuffer in RAM and
    no GPU, no disk, no input device and no network card."""
    vars_copy = Path(tempfile.mkdtemp()) / "vars.fd"
    vars_copy.write_bytes(Path(varstore).read_bytes())
    return ["-M", "virt,gic-version=3,acpi=off,iommu=smmuv3", "-cpu", "max", "-m", "2048", "-smp", "4",
            "-display", "none", "-serial", "stdio", "-nic", "none", "-no-reboot",
            "-qmp", f"unix:{sock},server,nowait", "-device", "ramfb",
            "-drive", f"if=pflash,format=raw,readonly=on,file={firmware}",
            "-drive", f"if=pflash,format=raw,file={vars_copy}",
            "-drive", f"if=none,id=esp,format=raw,file=fat:rw:{esp}",
            "-device", "virtio-scsi-pci,id=scsi" + CONFINED, "-device", "scsi-hd,drive=esp,bus=scsi.0"]


def judge_desktop(lines, elf):
    """The boot into userspace with every capsule spawned, then the compositor
    on the framebuffer and the shell up."""
    failed = judge_core(lines, elf, USER_MARKERS, USER_NEVER)
    # The compositor runs beside init, so its line has no place among those.
    failed += judge_core(lines, elf, [ON_FRAMEBUFFER, DESKTOP_UP], [])
    return failed


def picture(sock, out):
    """What is wrong with the screen of the running guest, or nothing. The
    frame is kept at `out`."""
    try:
        qmp.screendump(str(sock), str(out))
        why = frame.dark(out.read_bytes())
    except (OSError, RuntimeError, ValueError) as e:
        return [f"no picture of the screen: {e}"]
    return [why] if why else []


def desktop_cases():
    """Return the boot log cases and expected verdicts."""
    good = USER_MARKERS[:-1] + [ON_FRAMEBUFFER + "1024x768, canvas 1024x768 at scale 1.00", USER_DONE,
                                "[SPLASH] stepped aside at 11640 ms: the desktop is up"]
    return [
        ("esp-desktop", good, True),
        ("esp-desktop", good[:-1], False),
        ("esp-desktop", good[:-1] + ["[SPLASH] stepped aside at 60000 ms: the desktop never came"], False),
        ("esp-desktop", [line for line in good if ON_FRAMEBUFFER not in line], False),
        ("esp-desktop", [line for line in good if line != USER_DONE], False),
        ("esp-desktop", good + ["[TRAP] KERNEL FATAL TRAP: Data Abort"], False),
    ]
