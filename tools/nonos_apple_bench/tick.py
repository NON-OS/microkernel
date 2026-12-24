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
"""The timers of the booting core as FIQs, on emulated cores.

An Apple core raises its timers as FIQs with no interrupt controller between.
virt sends them to a GICv3, which this kernel, given an AIC, never sets up. The
reset code sets it up first, with both EL1 timers in Group 0: a GICv3 raises
those as FIQs, and a timer that is masked lowers its own again, so the kernel
serves them as it does on an Apple core and never talks to the GIC.
"""

from check_apple_stage1 import mov64

GICD_CTLR, GICR, SGI = 0x0800_0000, 0x080A_0000, 0x080B_0000
# The interrupt ids of the virtual and the physical EL1 timer on virt.
TIMERS = 1 << 27 | 1 << 30
# (address, word): affinity routing and Group 0 on, the redistributor awake,
# the timers in Group 0, then enabled.
WRITES = ((GICD_CTLR, 1 << 4 | 1), (GICR + 0x14, 0), (SGI + 0x80, 0xFFFF_FFFF & ~TIMERS), (SGI + 0x100, TIMERS))
STR_W6_X5 = 0xB900_00A6
# ICC_SRE_EL2, ICC_PMR_EL1 and ICC_IGRPEN0_EL1: registers, not memory, for the
# CPU interface, every priority let through, Group 0 signalled.
SYSREGS = ((0xD51C_C9A6, 0xF), (0xD518_4606, 0xFF), (0xD518_CCC6, 1))
ISB = 0xD503_3FDF


def code():
    """The instructions, at EL2 with the MMU off; they change x5 and x6."""
    words = []
    for msr_x6, value in SYSREGS[:1]:
        words += mov64(6, value) + [msr_x6, ISB]
    for at, value in WRITES:
        words += mov64(5, at) + mov64(6, value) + [STR_W6_X5]
    for msr_x6, value in SYSREGS[1:]:
        words += mov64(6, value) + [msr_x6]
    return b"".join(w.to_bytes(4, "little") for w in words + [ISB])
