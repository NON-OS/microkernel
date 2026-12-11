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

"""A booted row verdict: passed only when the selftest ran to its end and
its checker passed it, and every device line the row expects is in the log.
Every other ending has a code, and a row can carry several."""

import re

from .watch import STOPPED

PASS = "pass"
FAIL = "fail"

FIRMWARE_REFUSED = "HWM-FIRMWARE-REFUSED"
NO_LOADER = "HWM-NO-LOADER"
PANIC = "HWM-PANIC"
SPAWN = "HWM-SPAWN"
QEMU_EXIT = "HWM-QEMU-EXIT"
TIMEOUT = "HWM-TIMEOUT"
SELFTEST = "HWM-SELFTEST"
DEVICE = "HWM-DEVICE"
NOT_IN_IMAGE = "HWM-NOT-IN-IMAGE"
NOT_PORTED = "HWM-NOT-PORTED"
CODES = (FIRMWARE_REFUSED, NO_LOADER, PANIC, SPAWN, QEMU_EXIT, TIMEOUT, SELFTEST, DEVICE, NOT_IN_IMAGE,
         NOT_PORTED)

# The boot manager of OVMF, when the loader of the image fails its signature check.
DENIED = re.compile(r"failed to load Boot\w+ .*: Access Denied")
# Where the firmware handed over: the first line of the loader on serial.
LOADER = "NONOS"
PANIC_LINE = re.compile(r"KERNEL PANIC|\[PANIC")
SPAWN_LINE = "[INIT] capsule spawn incomplete"
# Where the riscv64 port stops today (scripts/check_riscv64_boot.py).
PORT_STOP = "[VM] riscv64: the VM layer is not ported"


def launcher_ending(out):
    """What tools/nonos-qemu said when the boot ended without its pattern;
    None when the runner stopped it because the firmware had nothing left to
    boot, which the lines already explain of the log."""
    if STOPPED in out:
        return None
    if "QEMU stopped" in out:
        return QEMU_EXIT
    if "not on the serial console after" in out:
        return TIMEOUT
    if SPAWN_LINE in out:
        return SPAWN
    return QEMU_EXIT


def judge(launcher_rc, launcher_out, log, checker_rc, expect, spawn=()):
    """(status, [(code, detail)]) in the order a reader checks them."""
    bad = []
    denied = DENIED.search(log)
    if denied:
        bad.append((FIRMWARE_REFUSED, denied.group(0)))
    elif LOADER not in log:
        bad.append((NO_LOADER, "the serial log never shows the NONOS loader"))
    if PANIC_LINE.search(log):
        bad.append((PANIC, "the kernel panicked"))
    if SPAWN_LINE in log:
        bad.append((SPAWN, SPAWN_LINE))
    if launcher_rc != 0:
        code = launcher_ending(launcher_out)
        if code and (code, SPAWN_LINE) not in bad:
            bad.append((code, last_words(launcher_out)))
    if checker_rc != 0:
        bad.append((SELFTEST, f"attack_suite_check exit {checker_rc}"))
    bad += [(DEVICE, f"no line {line!r}") for line in expect if line not in log]
    # A driver the image never started: the row tested nothing of its device.
    bad += [(NOT_IN_IMAGE, f"{name} never spawned; the image does not carry it")
            for name in spawn if f"[SPAWN] name={name} " not in log]
    return (FAIL if bad else PASS), bad


def judge_arch(check_rc, check_out, log, expect):
    """An aarch64 or riscv64 row: its boot check passed, every line it expects
    is in the log, and the kernel did not stop where its port ends."""
    bad = []
    if check_rc != 0:
        bad.append((SELFTEST, last_words(check_out)))
    if PORT_STOP in log:
        bad.append((NOT_PORTED, PORT_STOP))
    bad += [(DEVICE, f"no line {line!r}") for line in expect if line not in log]
    return (FAIL if bad else PASS), bad


def last_words(out):
    lines = [x for x in out.splitlines() if x.strip()]
    return lines[-1][:200] if lines else "the launcher said nothing"
