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
"""Match ordered core boot markers and map trap addresses to the image."""

from check_kernel_elf import PF_X, PT_LOAD


# A boot without a NONOS loader has no evidence for the bootloader check, so it must stop there, never start userspace (C-50).
STOP = "[ERROR] bootloader not admitted by the kernel's check; stopping"
CORE_MARKERS = ["[KSEC] 4/4 sections mapped as declared", "[NONOS] Core ready",
                "[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer", STOP]
NEVER = ["[TRAP]", "KERNEL FATAL TRAP", "[BOOT] refused", ") is left out: ", "KERNEL PANIC",
         "[UKERNEL] Entering userspace", "[INIT] Starting"]

# The kernel TTBR1 alias of its image: KERNEL_SPACE_START plus the link
# address (src/arch/aarch64/mmu/geometry.rs), where it runs once `move_high`
# has moved it and said so on the console (src/arch/aarch64/boot/high.rs).
KERNEL_HIGH = 0xFFFF_8000_0000_0000
RUNS_HIGH = "[MMU] the kernel runs from TTBR1"


def image_address(lines, addr):
    """The link address an ELR names: the value itself or its address before aliasing, once the
    log says the kernel moved there. Before that line a high ELR is no
    address of the image."""
    if addr >= KERNEL_HIGH and RUNS_HIGH in lines:
        return addr - KERNEL_HIGH
    return addr


def trap_lines(lines):
    return [line for line in lines if line.startswith("[TRAP]")]


def in_text(elf, addr):
    return elf is None or any(
        t == PT_LOAD and f & PF_X and v <= addr < v + m for t, f, v, m in elf.segments())


def judge_core(lines, elf, markers=CORE_MARKERS, never=NEVER):
    failed = []
    at = 0
    for marker in markers:
        hits = [i for i, line in enumerate(lines) if marker in line]
        if not hits:
            failed.append(f"marker never printed: {marker}")
        elif hits[0] < at:
            failed.append(f"marker out of order: {marker}")
        else:
            at = hits[0]
    for bad in never:
        for line in lines:
            if bad in line:
                failed.append(f"forbidden line: {line}")
    return failed

def ran_on(lines):
    """A terminal trap parks the CPU, so no kernel line may follow the last one."""
    failed = [f"the boot reached Core ready: {line}" for line in lines if "[NONOS] Core ready" in line]
    last = max((i for i, line in enumerate(lines) if line.startswith("[TRAP]")), default=len(lines))
    return failed + [f"the boot ran past the trap: {line}" for line in lines[last + 1:]
                     if line.strip() and not line.startswith("qemu-system-")]
