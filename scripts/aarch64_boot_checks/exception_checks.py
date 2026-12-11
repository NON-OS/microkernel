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
"""Judge the breakpoint and kernel-abort vector cells."""

import re
from .core import image_address, in_text, ran_on, trap_lines


HEX = r"0x([0-9A-F]{16})"
SP0_LINE = re.compile(rf"^\[TRAP\] SP_EL0 vector sync esr={HEX} elr={HEX} spsr={HEX} sp={HEX}$")
SP0_ESR = 0xF2005350
SP0_MARK = 0x0000535053505350
BRK_5350 = (0xD4200000 | (0x5350 << 5)).to_bytes(4, "little")
SPSR_M_EL1T = 0b0100

ABORT_LINE = re.compile(rf"^\[TRAP\] KERNEL FATAL TRAP: Page Fault esr={HEX} elr={HEX} sp={HEX} origin=EL1$")
ABORT_DETAIL = "[TRAP] far=0x0000400000000000 read not-present EL1"

EC_DATA_ABORT_SAME = 0x25
DFSC_TRANSLATION_L0 = 0x04
WNR = 1 << 6

def judge_sp0(lines, elf):
    failed = []
    traps = trap_lines(lines)
    if len(traps) != 1:
        failed.append(f"want exactly one [TRAP] line, got {len(traps)}")
    match = next((SP0_LINE.match(t) for t in traps if SP0_LINE.match(t)), None)
    if not match:
        return failed + ["no line of the form `[TRAP] SP_EL0 vector sync esr=.. elr=.. spsr=.. sp=..`"]
    esr, elr, spsr, sp = (int(g, 16) for g in match.groups())
    if esr != SP0_ESR:
        failed.append(f"esr {esr:#x}, want {SP0_ESR:#x} (EC 0x3C, IL, imm 0x5350)")
    if spsr & 0xF != SPSR_M_EL1T:
        failed.append(f"saved SPSR.M {spsr & 0xF:#06b}, want {SPSR_M_EL1T:#06b} (EL1 on SP_EL0)")
    if sp != SP0_MARK:
        failed.append(f"sp {sp:#x}, want the SP_EL0 the proof loaded, {SP0_MARK:#x}")
    if not in_text(elf, image_address(lines, elr)):
        failed.append(f"elr {elr:#x} lies in no executable segment of the image")
    elif elf is not None and elf.read(image_address(lines, elr), 4) != BRK_5350:
        failed.append(f"the instruction at elr {elr:#x} is not `brk #0x5350`")
    return failed + ran_on(lines)

def judge_abort(lines, elf):
    failed = []
    traps = trap_lines(lines)
    if len(traps) != 2:
        failed.append(f"want exactly two [TRAP] lines, got {len(traps)}")
    match = next((ABORT_LINE.match(t) for t in traps if ABORT_LINE.match(t)), None)
    if not match:
        return failed + ["no line of the form `[TRAP] KERNEL FATAL TRAP: Page Fault esr=.. elr=.. sp=.. origin=EL1`"]
    esr, elr, _ = (int(g, 16) for g in match.groups())
    if (esr >> 26) & 0x3F != EC_DATA_ABORT_SAME:
        failed.append(f"esr {esr:#x} has EC {(esr >> 26) & 0x3F:#x}, want {EC_DATA_ABORT_SAME:#x} (data abort, same EL)")
    if esr & 0x3F != DFSC_TRANSLATION_L0:
        failed.append(f"esr {esr:#x} has DFSC {esr & 0x3F:#x}, want {DFSC_TRANSLATION_L0:#x} (level 0 translation)")
    if esr & WNR:
        failed.append(f"esr {esr:#x} says write, the proof reads")
    if not in_text(elf, image_address(lines, elr)):
        failed.append(f"elr {elr:#x} lies in no executable segment of the image")
    if traps.count(ABORT_DETAIL) != 1 or traps.index(ABORT_DETAIL) != traps.index(match.group(0)) + 1:
        failed.append(f"the report is not followed by `{ABORT_DETAIL}`")
    return failed + ran_on(lines)
