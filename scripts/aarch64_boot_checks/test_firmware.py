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
"""Test firmware, interrupt controller and capsule boot verdicts."""

from .core import CORE_MARKERS, STOP
from .firmware_checks import (
    CAPSULES_SPAWNED, CAPSULE_MARKERS, HANDOFF, SME_REFUSED, UBOOT, UBOOT_MARKERS, USER_DONE, USER_MARKERS,
)
from .machine_checks import AIC_LINE, AIC_MARKERS


def firmware_cases():
    """Return the boot log cases and expected verdicts."""
    good_core = CORE_MARKERS[:]
    return [
        ("esp", [HANDOFF] + good_core, True),
        ("apple-aic", AIC_MARKERS, True),
        ("apple-aic", ["[NONOS] dtb at 0x0000000048000000",
                       "[BOOT] refused: device tree: the device tree names no GIC or AIC this kernel drives"], False),
        # Recognised and refused at the tree, as before the AIC had a driver.
        ("apple-aic", AIC_MARKERS[:2] + ["[BOOT] refused: device tree: the device tree names an Apple AIC, "
                                         "which this kernel does not drive yet"], False),
        ("apple-aic", AIC_MARKERS[:3], False),
        ("apple-aic", AIC_MARKERS[:2] + AIC_MARKERS[3:], False),
        ("apple-aic", AIC_MARKERS[:3] + ["[TRAP] KERNEL FATAL TRAP: Data Abort esr=0x0000000096000010 "
                                         "elr=0xFFFF800040123456 sp=0xFFFFFF0000017000 origin=EL1"], False),
        ("apple-aic", AIC_MARKERS[:3] + ["[AIC] AIC3 up: 288 interrupts on 1 die(s), every one masked",
                                         "[BOOT] refused: interrupt controller: x"], False),
        ("apple-aic", AIC_MARKERS[:3] + ["[BOOT] refused: interrupt controller: "
                                         "the Apple AIC's registers run past its core window"], False),
        ("apple-aic", [AIC_MARKERS[0], AIC_LINE.replace("AIC3", "AIC2")] + AIC_MARKERS[2:], False),
        ("apple-aic", [AIC_MARKERS[0], AIC_LINE.replace("interrupt-cells=3", "interrupt-cells=4")]
         + AIC_MARKERS[2:], False),
        ("apple-aic", good_core, False),
        ("apple-aic", AIC_MARKERS[:2] + ["[BOOT] refused: device tree: "
                                         "a cell count or interrupt specifier is unreadable"], False),
        ("uboot-userspace", UBOOT_MARKERS, True),
        ("uboot-userspace", ["U-Boot 2026.07 (Jan 01 1980 - 00:00:00 +0000)"] + USER_MARKERS, True),
        ("uboot-userspace", USER_MARKERS, False),
        ("uboot-userspace", USER_MARKERS[:1] + [UBOOT] + USER_MARKERS[1:], False),
        ("uboot-userspace", ["[BOOT] " + UBOOT] + USER_MARKERS, False),
        ("uboot-userspace", UBOOT_MARKERS[:-1], False),
        ("uboot-userspace", UBOOT_MARKERS[:5] + ["[BOOT-ATTEST] bootloader refused, code 203", STOP], False),
        ("uboot-userspace", UBOOT_MARKERS[:-1] + ["[TRAP] KERNEL FATAL TRAP: Page Fault esr=0x000000009600004F "
                                                  "elr=0xFFFF8000758198E4 sp=0xFFFFFF00000171A0 origin=EL1",
                                                  USER_DONE], False),
        ("esp-userspace", USER_MARKERS, True),
        ("esp-capsules", CAPSULE_MARKERS, True),
        ("esp-capsules", CAPSULE_MARKERS[:-1], False),
        ("esp-capsules", CAPSULE_MARKERS[:-1] + [SME_REFUSED + ", not offered, pid=7 elr=0x0 signal=SIGILL"], False),
        ("esp-capsules", CAPSULE_MARKERS[:-1] + ["[SME-EL0] FAIL za"], False),
        ("esp-capsules", CAPSULE_MARKERS[:-1] + ["[TIDE-CLASS] FAIL sme and dot differ"], False),
        ("esp-capsules", USER_MARKERS, False),
        ("esp-capsules", CAPSULE_MARKERS[:-1], False),
        ("esp-capsules", CAPSULE_MARKERS[:-1] + ["[SYSCALL-PROOF] FAIL loop"], False),
        ("esp-capsules", USER_MARKERS[:-1] + ["[ERROR] RAMFS: not built into this kernel"] + CAPSULES_SPAWNED[1:]
         + [USER_DONE], False),
        ("esp-capsules", USER_MARKERS[:-1] + [CAPSULES_SPAWNED[1], CAPSULES_SPAWNED[0]] + CAPSULES_SPAWNED[2:]
         + [USER_DONE], False),
        ("esp-capsules", USER_MARKERS[:-1] + ["[TRAP] kernel stack overflow cpu=0 stack=0xFFFFFE8000010000.."
                                              "0xFFFFFE8000018000 esr=0x0000000096000047"], False),
        ("esp-userspace", [HANDOFF] + good_core, False),
        ("esp-userspace", USER_MARKERS[:4] + ["[BOOT-ATTEST] bootloader refused, code 203", STOP], False),
        ("esp-userspace", USER_MARKERS[:-1], False),
        ("esp-userspace", USER_MARKERS[:4] + USER_MARKERS[5:], False),
        ("esp-userspace", [USER_MARKERS[0], USER_MARKERS[4]] + USER_MARKERS[1:4] + USER_MARKERS[5:], False),
        ("esp-userspace", USER_MARKERS[:6] + ["[TRAP] KERNEL FATAL TRAP: Page Fault esr=0x000000009600004F "
                                              "elr=0xFFFF8000758198E4 sp=0xFFFFFF00000171A0 origin=EL1"], False),
        ("esp", good_core, False),
        ("esp", good_core[:1] + [HANDOFF] + good_core[1:], False),
        ("esp", [HANDOFF.replace("verified=1", "verified=0")] + good_core, False),
        ("esp", ["[FATAL] kernel self-attestation invalid", HANDOFF] + good_core, False),
        ("esp", [HANDOFF] + good_core + ["[INIT] Starting"], False),
    ]
