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
"""Judge timer FIQ delivery and SME state preservation."""

import re
from .core import judge_core
from .firmware_checks import SME_GRANTED


# The EL1 physical PPI for the virt timer (src/arch/aarch64/timer/preemption).
FIQ_MOVED = [f"[FIQ-PROOF] cpu={cpu} tick intid=30 in Group 0" for cpu in range(4)]
FIQ_TOOK = [f"[FIQ-PROOF] cpu={cpu} took 100 ticks as FIQ" for cpu in (1, 2, 3)]
# SME at the 512-bit vector the proof asks for (src/arch/aarch64/fpu/sme_proof.rs).
SME_HELD = re.compile(r"^\[SME-PROOF\] svl=64 sme2=[01] saved=yes entering-zeroed=yes restored=yes$")
SME_SWITCH = "[SME-PROOF] switch: a=yes b=yes"
SME_REDIRECT = "[SME-REDIRECT] delivered=yes restored=yes handler-sme=discarded"
SME_THREAD = re.compile(r"^\[SME-REDIRECT\] thread: marked=yes entry-clean=yes handler-sme=yes z-p-za=yes "
                        r"zt0=(yes|none) q=yes svcr-fpsr-fpcr=yes tpidr2=yes$")

def judge_timer_fiq(lines, elf):
    failed = [f"never printed: {line}" for line in FIQ_MOVED + FIQ_TOOK if line not in lines]
    failed += [f"forbidden line: {line}" for line in lines
               if "left in Group 1" in line or "FIQ EL" in line]
    return failed + judge_core(lines, elf)


def judge_sme(lines, elf):
    sme = [line for line in lines if line.startswith("[SME-PROOF]")]
    held = len(sme) == 2 and SME_HELD.match(sme[0]) and sme[1] == SME_SWITCH
    failed = [] if held else [f"SME proof lines: {sme}"]
    redirect = [line for line in lines if line.startswith("[SME-REDIRECT]")]
    if redirect[:1] != [SME_REDIRECT]:
        failed.append(f"want `{SME_REDIRECT}` first, got {redirect}")
    thread = SME_THREAD.match(redirect[1]) if len(redirect) == 2 else None
    # The round trip line records whether SME2 held ZT0.
    sme2 = held and sme[0].split()[2] == "sme2=1"
    if not thread or (thread.group(1) == "yes") != sme2:
        failed.append(f"want the thread redirect's line second, its zt0 as sme2 says, got {redirect}")
    return failed + judge_core(lines, elf)


def judge_sme_nofa64(lines, elf):
    granted = [line for line in lines if line.startswith(SME_GRANTED)]
    failed = [] if len(granted) == 1 and granted[0].endswith(" fa64=0") else [
        f"want one [SME] line ending fa64=0, got {granted}"]
    return failed + judge_sme(lines, elf)
