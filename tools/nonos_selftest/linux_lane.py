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

"""The Linux lane: /bin/suite under the Linux personality, make lane in the
copy. Its image is the desktop profile with every Linux guest built, signed
and proven, and the store packed with them. That build is the step of the lane under the build bound, so the boot bound is the boot alone: with
both under one hour the lane ran out before the suite printed a line, and
all three attacks were reported never attempted."""

import re

from .halt import fatal

PANIC = re.compile(r"KERNEL PANIC|\[PANIC")
ATTEMPT = re.compile(r"\[ATTACK\] linux-[^\n]*")
ATTACKS = ("linux-fs-escape", "linux-foreign-memory", "linux-raw-syscall")
# The probes of /bin/suite whose attempts are attack lines
# (userland/linux_guests/src/attack_line.rs), in the order the suite runs
# them, before every other probe.
GUESTS = ("native", "bounds", "fs", "proc", "separation")
# The suite prints its attacks among its first probes, once the desktop
# profile is up under emulation; these leave several-fold room.
BEFORE_FIRST = 1200
BETWEEN = 300

# What the boot and its build both give make: the same variables, so the
# the make of the boot finds the outputs current of the build.
VARS = ["NONOS_DEV=1", "NONOS_LINUX_GUESTS=1", "LINUX_GUEST_SET=suite", "NONOS_TEST_IMAGE=1"]
# The machine of a make lane boot: an intel-iommu with interrupt remapping
# and every virtio device behind it (mk/10-qemu.mk), the machine of the IOMMU
# lane. A test image confines device DMA, so on a machine with no unit the
# kernel stops at once (src/memory/iommu/no_iommu_refusal.rs).
IOMMU = "QEMU_IOMMU=intel"
def build_cmd():
    """What nonos-mk-run-serial-log boots, built and not booted (mk/40-boot-qemu.mk)."""
    return ["make", "--no-print-directory", "nonos-mk-run-serial-log-image", *VARS]


def boot_cmd(log):
    """The image build_cmd made, booted and not built again: the run target
    re-enters the ESP pack, which rebuilds the loader and attests the kernel
    again inside the bound of the boot. The network is isolated, as that of
    the capsule boot: on nat the desktop fetched the anonymity directory
    through an uplink beside the suite, which needs no peer past the host."""
    return ["make", "--no-print-directory", "nonos-mk-run-serial-log-boot", f"QEMU_SERIAL_LOG={log}",
            "QEMU_NET_MODE=isolated", IOMMU, *VARS]


def until():
    """The summary of every attack probe. The first line of each attack is
    not the end: the suite shows all three by the first attempt of fs, and
    a boot stopped then never printed the rest of fs, proc or separation."""
    return [rf"\[GUEST\] {g} (?:held|BROKEN): " for g in GUESTS]


def last_line(body):
    lines = [line for line in body.splitlines() if line.strip()]
    return repr(lines[-1][:200]) if lines else "none"


class Stalled:
    """Why the Linux boot can no longer show its attacks, or None: a kernel
    panic; no attack line BEFORE_FIRST s after the first serial line; or
    nothing new BETWEEN s after the last. It names the last line of the serial, so
    the report says where the boot stopped, not only that the bound came."""

    def __init__(self, clock=None):
        import time
        self.clock = clock or time.monotonic
        self.first = None
        self.count = 0
        self.moved = None

    def __call__(self, body):
        if PANIC.search(body):
            return f"the kernel panicked; the serial's last line: {last_line(body)}"
        if why := fatal(body):
            return why
        now = self.clock()
        if not body:
            return None
        if self.first is None:
            self.first = self.moved = now
        attempts = ATTEMPT.findall(body)
        if len(attempts) != self.count:
            self.count, self.moved = len(attempts), now
            return None
        if not attempts and now - self.first >= BEFORE_FIRST:
            return (f"no [ATTACK] linux- line {BEFORE_FIRST} s after the first serial line; "
                    f"the serial's last line: {last_line(body)}")
        if attempts and now - self.moved >= BETWEEN:
            return (f"the suite stalled: nothing new for {BETWEEN} s after {attempts[-1]!r}; "
                    f"the serial's last line: {last_line(body)}")
        return None

