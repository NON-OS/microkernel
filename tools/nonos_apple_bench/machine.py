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
"""The machine iBoot hands over, as far as a guest can hold one.

The Apple device tree and boot arguments of scripts/check_apple_stage1.py,
with RAM at 4 GiB, since a guest address has 40 bits under
Hypervisor.framework and the RAM of an M5 starts at bit 40. Every register
window is guest RAM: a write stays, a read gives what was last written. The
words a driver reads before it writes are seeded (`seeds`). Those of the AIC
are the ones of scripts/check_apple_kernel.py; those of the DARTs are chosen
here, not read from an M5.
"""

import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import check_apple_kernel as kernel_check  # noqa: E402
import check_apple_stage1 as stage_check  # noqa: E402
from check_apple_stage1 import adt_node, adt_write, strs, u32, u64s  # noqa: E402
from . import tick  # noqa: E402

VIRT_RAM = 0x4000_0000
GUEST_GIB = 9
RAM, RAM_SIZE = 0x1_0000_0000, 4 << 30
LOAD = RAM + 0x0100_0000
# Room for a boot object with the desktop in its kernel.
ADT = RAM + 0x1000_0000
ARGS = RAM + 0x1100_0000
TOP = RAM + 0x1200_0000
ENTRY = LOAD + 0x800
VIRT_BASE = 0xFFFF_FE00_0000_0000
SOC = 0x8142
# docs/hardware/apple-m5-j813-adt.tsv gives the length of the AIC window.
AIC, AIC_LEN, IACK = 0x4F00_0000, kernel_check.AIC_WINDOW, 0x4_0000
PMGR, UART = 0x4E00_0000, 0x4C00_0000
IMPL = (0x4D00_0000, 0x4D10_0000)
DARTS, DART_LEN = (0x4B00_0000, 0x4B10_0000), 0x4000
# PARAMS3: 42-bit output and input addresses. PARAMS4: 16 streams.
DART_PARAMS = (42 << 24 | 42 << 16, 16)
# The panel of a MacBook Air M5: 2560 by 1664, 30-bit colour in 32.
PANEL = RAM + 0xC000_0000
WIDTH, HEIGHT, STRIDE, DEPTH = 2560, 1664, 10240, 30
# A run judged by its log gets a panel twice as tall: a full panel moves its
# older lines off, and the run is read from the last panel alone.
LOG_HEIGHT = 2 * HEIGHT


def height(desktop):
    return HEIGHT if desktop else LOG_HEIGHT


def _cpu(index, reg, state):
    return adt_node(f"cpu{index}", [("reg", u32(reg)), ("cpu-impl-reg", u64s(IMPL[index], 0x9010)),
                                    ("state", strs(state))])


def _dart(index, base):
    mappers = [adt_node(f"mapper-bench{index}-{stream}",
                        [("compatible", strs("iommu-mapper")), ("reg", u32(stream)),
                         ("AAPL,phandle", u32(0x100 + 16 * index + stream))]) for stream in (0, 1)]
    return adt_node(f"dart-bench{index}", [("compatible", strs("dart,t8110")), ("reg", u64s(base, DART_LEN)),
                                           ("page-size", u32(0x4000)), ("vm-base", u64s(0x4000))], mappers)


def adt():
    """The Apple device tree: one core running and one waiting, the AIC, two
    DARTs, the power manager and a UART."""
    cells = [("#address-cells", u32(2)), ("#size-cells", u32(2))]
    tree = adt_node("device-tree", [("compatible", strs("NONOS-BENCH", "AppleARM"))] + cells, [
        adt_node("chosen", [("dram-base", u64s(RAM)), ("dram-size", u64s(RAM_SIZE)),
                            ("random-seed", stage_check.SEED)]),
        adt_node("cpus", [], [_cpu(0, 0, "running"), _cpu(1, 0x100, "waiting")]),
        adt_node("arm-io", [("compatible", strs("arm-io,t8142"))] + cells + [("ranges", u64s(0, 0, 1 << 32))], [
            adt_node("aic", [("compatible", strs("aic,3")), ("reg", u64s(AIC, AIC_LEN)),
                             ("aic-iack-offset", u64s(IACK))]),
            *[_dart(i, base) for i, base in enumerate(DARTS)],
            adt_node("pmgr", [("compatible", strs("pmgr1,t8142")), ("reg", u64s(PMGR, 0x10_0000))]),
            adt_node("uart0", [("compatible", strs("uart-1,samsung")), ("reg", u64s(UART, 0x4000))])])])
    out = bytearray()
    adt_write(tree, out)
    return bytes(out)


def boot_args(adt_len, height=HEIGHT):
    args = bytearray(112 + 608 + 16)
    struct.pack_into("<HH", args, 0, 2, 2)
    struct.pack_into("<QQQQ", args, 8, VIRT_BASE, RAM, RAM_SIZE, TOP)
    struct.pack_into("<QQQQQQ", args, 40, PANEL, 0, STRIDE, WIDTH, height, DEPTH)
    struct.pack_into("<I", args, 88, SOC)
    struct.pack_into("<Q", args, 96, VIRT_BASE + (ADT - RAM))
    struct.pack_into("<I", args, 104, adt_len)
    return bytes(args)


def stub(timer_fiq=False):
    """The reset code: HCR_EL2.E2H set, then the stage with the arguments.
    With `timer_fiq`, the timers raised as FIQs first (tick.py)."""
    return (tick.code() if timer_fiq else b"") + stage_check.iboot_stub(ARGS, ENTRY, True)


def seeds():
    """(address, bytes) of the registers read before anything writes them."""
    out = [(AIC + 0x4, u32(kernel_check.AIC_INFO1)), (AIC + 0xC, u32(kernel_check.AIC_INFO3))]
    return out + [(base + 0x8, struct.pack("<II", *DART_PARAMS)) for base in DARTS]
