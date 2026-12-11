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
"""Judge CPU and thread stack guard fault evidence."""

import re
from .core import image_address, in_text, ran_on, trap_lines
from .exception_checks import EC_DATA_ABORT_SAME, HEX, WNR


OVERFLOW_LINE = re.compile(rf"^\[TRAP\] kernel stack overflow cpu=(\d+) stack={HEX}\.\.{HEX} "
                           rf"esr={HEX} far={HEX} elr={HEX} spsr={HEX} sp={HEX}$")
OVERFLOW_THROUGH = "[TRAP-PROOF] cpu=1 stopped; the boot CPU's stack came through"
# src/arch/aarch64/mmu/stack_window.rs: the stack for CPU n is the lower half of
# slot n + 1, and the half below it is never mapped.
STACK_WINDOW = 0xFFFF_FE80_0000_0000
STACK_SLOT = 0x1_0000
STACK_SIZE = 0x8000
FRAME_SIZE = 304
DFSC_TRANSLATION = range(0x04, 0x08)
# src/arch/aarch64/mmu/thread_stacks.rs: thread slots start at the first
# 2 MiB the CPU stacks' nine level 3 tables leave free.
THREAD_FIRST = STACK_WINDOW + 9 * 0x20_0000
THREADS_TAKEN = re.compile(rf"^\[TRAP-PROOF\] thread stacks a={HEX} b={HEX} in use=(\d+)$")
THREAD_FREED = re.compile(r"^\[TRAP-PROOF\] stack a held 0x([0-9A-F]{16}) 0x([0-9A-F]{16}); "
                          r"freed=(\d) translates=(\d) in use=(\d+)$")

def judge_overflow(lines, elf):
    failed = []
    traps = trap_lines(lines)
    if len(traps) != 2:
        failed.append(f"want exactly two [TRAP] lines, got {len(traps)}")
    seen = []
    for line in traps:
        match = OVERFLOW_LINE.match(line)
        if not match:
            failed.append(f"not a stack overflow report: {line}")
            continue
        cpu = int(match.group(1))
        seen.append(cpu)
        failed += overflow_faults(match, STACK_WINDOW + (cpu + 1) * STACK_SLOT, lines, elf)
    if seen != [1, 0]:
        failed.append(f"overflow reports for CPUs {seen}, want CPU 1's then CPU 0's")
    if OVERFLOW_THROUGH not in lines:
        failed.append(f"never printed: {OVERFLOW_THROUGH}")
    elif len(traps) == 2 and not lines.index(traps[0]) < lines.index(OVERFLOW_THROUGH) < lines.index(traps[1]):
        failed.append("the boot CPU's line is not between the two reports")
    failed += [f"forbidden line: {line}" for line in lines
               if "never stopped" in line or "came back" in line or "KERNEL FATAL TRAP" in line]
    return failed + ran_on(lines)


def overflow_faults(match, want_low, lines, elf):
    """What is wrong with one stack overflow report, against the stack whose
    bottom is `want_low`."""
    failed = []
    cpu = int(match.group(1))
    low, high, esr, far, elr, _, sp = (int(g, 16) for g in match.groups()[1:])
    if (low, high) != (want_low, want_low + STACK_SIZE):
        failed.append(f"cpu {cpu}: stack {low:#x}..{high:#x}, want the window slot "
                      f"{want_low:#x}..{want_low + STACK_SIZE:#x}")
    if (esr >> 26) & 0x3F != EC_DATA_ABORT_SAME:
        failed.append(f"cpu {cpu}: esr {esr:#x} is not a same-EL data abort")
    if esr & 0x3F not in DFSC_TRANSLATION or not esr & WNR:
        failed.append(f"cpu {cpu}: esr {esr:#x} is not a translation fault on a write")
    if not low - (STACK_SLOT - STACK_SIZE) <= far < low:
        failed.append(f"cpu {cpu}: far {far:#x} is not in the unmapped half below its stack")
    if not low - (STACK_SLOT - STACK_SIZE) <= sp < low + FRAME_SIZE:
        failed.append(f"cpu {cpu}: sp {sp:#x} is not at the bottom of its stack")
    if not in_text(elf, image_address(lines, elr)):
        failed.append(f"cpu {cpu}: elr {elr:#x} lies in no executable segment of the image")
    return failed


def judge_thread_stack(lines, elf):
    failed = []
    taken = next((THREADS_TAKEN.match(line) for line in lines if THREADS_TAKEN.match(line)), None)
    freed = next((THREAD_FREED.match(line) for line in lines if THREAD_FREED.match(line)), None)
    if not taken:
        return ["never printed the two thread stacks it took"]
    a, b = int(taken.group(1), 16), int(taken.group(2), 16)
    for name, top in (("a", a), ("b", b)):
        if not (top - STACK_SIZE - THREAD_FIRST) % STACK_SLOT == 0 or top - STACK_SIZE < THREAD_FIRST:
            failed.append(f"stack {name} top {top:#x} is not a thread slot of the window")
    if taken.group(3) != "2":
        failed.append(f"{taken.group(3)} thread slots in use after taking two")
    if not freed:
        failed.append("never said what freeing stack a did")
    elif freed.groups() != ("0000000000005A5A", "000000000000A5A5", "1", "0", "1"):
        failed.append(f"stack a after free: {freed.group(0)}")
    traps = trap_lines(lines)
    if len(traps) != 1:
        failed.append(f"want exactly one [TRAP] line, got {len(traps)}")
    match = next((OVERFLOW_LINE.match(t) for t in traps if OVERFLOW_LINE.match(t)), None)
    if not match:
        return failed + ["no stack overflow report"]
    failed += overflow_faults(match, b - STACK_SIZE, lines, elf)
    last = max(i for i, line in enumerate(lines) if line.startswith("[TRAP]"))
    return failed + [f"the boot ran past the trap: {line}" for line in lines[last + 1:]
                     if line.strip() and not line.startswith("qemu-system-")]
