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
"""Test core boot, trap syndromes and the high-memory cells."""

from .core import CORE_MARKERS
from .exception_checks import ABORT_DETAIL
from .machine_checks import HIGH_MARKERS, TERA_MARKERS


def early_boot_cases():
    """Return the boot log cases and expected verdicts."""
    good_sp0 = ["[NONOS] dtb at 0x0000000000000000",
                "[TRAP] SP_EL0 vector sync esr=0x00000000F2005350 "
                "elr=0x0000000040110110 spsr=0x00000000600003C4 sp=0x0000535053505350"]
    good_abort = ["[TRAP] KERNEL FATAL TRAP: Page Fault esr=0x0000000096000004 "
                  "elr=0x00000000400C6D5C sp=0x000000004140FB80 origin=EL1", ABORT_DETAIL]
    good_core = CORE_MARKERS[:]
    return [
        ("core", good_core, True),
        ("core", good_core[:3], False),
        ("core", [good_core[1], good_core[0]] + good_core[2:], False),
        ("core", good_core + ["[BOOT] refused: interrupt controller: x, mpidr=0x0000000000000000"], False),
        ("core", good_core + ["[SMP] cpu 1 (affinity 0x0000000000000001) is left out: it did not check in"], False),
        ("core", good_core + ["!!! KERNEL PANIC !!!"], False),
        ("core", good_core + ["[UKERNEL] Entering userspace"], False),
        ("core", good_core[:2] + ["[UKERNEL] Entering userspace", "[INIT] Starting"], False),
        ("trap-sp0", good_sp0, True),
        ("trap-sp0", [good_sp0[1].replace("F2005350", "F2005351")], False),
        ("trap-sp0", [good_sp0[1].replace("600003C4", "600003C5")], False),
        ("trap-sp0", good_sp0 + good_sp0[1:], False),
        ("trap-sp0", good_sp0 + ["[NONOS] Core ready"], False),
        ("trap-sp0", [good_sp0[1].replace("0x0000535053505350", "0x000000004140FB80")], False),
        ("trap-sp0", [good_sp0[1].replace(" elr=", " far=0x0000000000000000 elr=")], False),
        ("trap-sp0", good_sp0 + ["[NONOS] no usable device tree, assuming QEMU virt"], False),
        ("trap-sp0", good_sp0 + ["qemu-system-aarch64: terminating on signal 15"], True),
        ("trap-kernel-abort", good_abort, True),
        ("trap-kernel-abort", [good_abort[0].replace("96000004", "96000005"), ABORT_DETAIL], False),
        ("trap-kernel-abort", [good_abort[0].replace("96000004", "96000044"), ABORT_DETAIL], False),
        ("trap-kernel-abort", [good_abort[0].replace("96000004", "92000004"), ABORT_DETAIL], False),
        ("trap-kernel-abort", good_abort[:1], False),
        ("trap-kernel-abort", [ABORT_DETAIL, good_abort[0]], False),
        ("trap-kernel-abort", good_abort + ["[TRAP-PROOF] read of an unmapped address returned 0x0"], False),
        ("high-ram", HIGH_MARKERS, True),
        ("tera-ram", TERA_MARKERS, True),
        ("tera-ram", HIGH_MARKERS, False),
        ("tera-ram", TERA_MARKERS[:1] + ["[MMU] high alias incomplete: the kernel stays one to one"]
         + TERA_MARKERS[1:], False),
        ("tera-ram", TERA_MARKERS[:1] + ["[MMU] out of level 2 tables: RAM past here is not identity mapped"]
         + TERA_MARKERS[1:], False),
        ("tera-ram", [m.replace("4/4", "3/4") for m in TERA_MARKERS], False),
        ("high-ram", good_core, False),
        ("high-ram", HIGH_MARKERS[1:], False),
        ("high-ram", HIGH_MARKERS + ["[MMU] high alias incomplete: the kernel stays one to one"], False),
        ("high-ram", [m.replace("4/4", "3/4") for m in HIGH_MARKERS], False),
    ]
