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
"""Judge the high-memory and Apple interrupt controller cells."""

from .core import CORE_MARKERS, NEVER, judge_core


# the virt GIC node rewritten as an AIC3 at the same address, with the register
# windows the Linux apple,aic2 binding gives AIC2 and AIC3: core, then the event
# register. The SoC name is one the bindings do not list, so only the
# fallback can match. The node keeps the GIC phandle, so every
# interrupt-parent in the tree now names it.
AIC_BASE = 0x800_0000
AIC_CORE_SIZE = 0xC000
AIC_EVENT = AIC_BASE + AIC_CORE_SIZE
AIC_COMPATIBLE = ("apple,t8142-aic3", "apple,t8122-aic3")
AIC_LINE = (f"[DT] Apple AIC3 core=0x{AIC_BASE:016X}+0x{AIC_CORE_SIZE:016X} "
            f"event=0x{AIC_EVENT:016X}+0x{4:016X} interrupt-cells=3")
# The kernel takes the AIC, maps its windows and reads its capability
# registers. It reads the virt GIC distributor, where the INFO3 slot
# (GICD_TYPER2) is zero, so it must refuse the counts, never bring an AIC up
# on them, and never fault on the way.
AIC_PROBED = ("[BOOT] refused: interrupt controller: "
              "the Apple AIC reports interrupt counts this kernel does not accept")
AIC_MARKERS = ["[NONOS] dtb at", AIC_LINE, "[MMU] the kernel runs from TTBR1", AIC_PROBED]
# The refusal is the claim here, so it drops the refusal from NEVER; any other
# refusal still fails the cell, having no AIC_PROBED in it.
AIC_NEVER = [n for n in NEVER if n != "[BOOT] refused"] + [
    "[NONOS] Core ready", "names no GIC", "does not drive yet", "[AIC] AIC3 up"]

# Apple RAM starts above 4 GiB and m1n1 loads the kernel there. The virt RAM
# starts at 1 GiB, so the high-ram cell boots with 8 GiB, a device tree that
# declares only the part from 4 GiB, and a stub at the reset vector that does
# what m1n1 does: enter the Image at EL2, MMU off, x0 the tree.
HIGH_RAM_MIB = 8192
HIGH_KERNEL = 0x1_0008_0000
HIGH_DTB = 0x1_0800_0000
HIGH_DTB_LINE = f"[NONOS] dtb at 0x{HIGH_DTB:016X}"
HIGH_MARKERS = [HIGH_DTB_LINE, "[MMU] the kernel runs from TTBR1"] + CORE_MARKERS
HIGH_NEVER = NEVER + ["high alias incomplete", "W^X not held"]
# The virt memory node for HIGH_RAM_MIB, <0 0x40000000 2 0>, and the same RAM
# from 4 GiB up, <1 0 1 0x40000000>: one cell pair each, so the tree keeps
# its size and the property is rewritten in place.
VIRT_MEM_REG = bytes.fromhex("00000000400000000000000200000000")
HIGH_MEM_REG = bytes.fromhex("00000001000000000000000140000000")

# The Apple M3 and later start RAM at 1 TiB (the M5 device tree gives
# dram-base 0x100_0000_0000), past the 512 GiB one level 0 entry spans.
# The virt RAM starts at 1 GiB, so the tera-ram cell gives QEMU enough to reach
# past 1 TiB, backed by a sparse file so none of it is allocated until
# touched, and declares only TERA_RAM_SIZE of it from TERA_RAM_BASE. The
# Image and the tree go inside that, entered at EL2 by the high-ram stub.
TERA_QEMU_GIB = 1040
TERA_RAM_BASE = 0x100_0000_0000
TERA_RAM_SIZE = 8 << 30
TERA_KERNEL = TERA_RAM_BASE + 0x8_0000
TERA_DTB = TERA_RAM_BASE + 0x800_0000
TERA_DTB_LINE = f"[NONOS] dtb at 0x{TERA_DTB:016X}"
TERA_MARKERS = [TERA_DTB_LINE, "[MMU] the kernel runs from TTBR1"] + CORE_MARKERS
TERA_NEVER = HIGH_NEVER + ["out of level 2 tables", "not identity mapped"]
# The virt memory node for TERA_QEMU_GIB from 1 GiB, <0 0x40000000 0x104 0>,
# and TERA_RAM_SIZE from 1 TiB, <0x100 0 2 0>, rewritten in place.
TERA_VIRT_MEM_REG = bytes.fromhex("0000000040000000" "0000010400000000")
TERA_MEM_REG = bytes.fromhex("0000010000000000" "0000000200000000")

def judge_high(lines, elf):
    return judge_core(lines, elf, HIGH_MARKERS, HIGH_NEVER)

def judge_tera(lines, elf):
    return judge_core(lines, elf, TERA_MARKERS, TERA_NEVER)


def judge_aic(lines, elf):
    return judge_core(lines, elf, AIC_MARKERS, AIC_NEVER)
