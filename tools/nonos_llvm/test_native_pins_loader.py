# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pin table of adr/0008 under mawk and gawk, on what the loader reads
beside the code. The loader reads PT_DYNAMIC and the DT_RELA table from
the file, so each must lie in PT_LOAD file bytes, which the digest
covers. Refused, no table written: hello with its PT_DYNAMIC running past
its PT_LOAD, and with a DT_RELASZ running past it. With --traps, a label
held through a name the list holds but no function symbol carries: a
section g over f. Each planted revert is caught."""

import struct
import unittest
from pathlib import Path

from nonos_llvm import pin_elf
from nonos_llvm.test_dev_probe_build import BUILT, MUSL
from nonos_llvm.test_native_pins_held import OWN, Held

DYNAMIC = 2
PLANTS = {
    "a PT_DYNAMIC past its PT_LOAD taken": ("bytes.sh", "if (!within($2, $3))", "if (0)"),
    "a DT_RELA table past its PT_LOAD taken": ("bytes.sh", "|| !mapped(rela, size)", ""),
    "the dynamic records not read": ("table.sh", '\tdynamic_ok "$1"\n', "\n"),
    "a label held through another name": [("held.awk", "sized[hex($2), s] = sized[hex($2), s]", 'sized[hex($2)] = sized[hex($2)]'),
                                          ("held.awk", "split(sized[$2 + 0, $4]", "split(sized[$2 + 0]")],
}


def dynamic(data):
    """The byte of the PT_DYNAMIC header of data, and its offset and size."""
    phoff, = struct.unpack_from("<Q", data, 0x20)
    count, = struct.unpack_from("<H", data, 0x38)
    at = next(phoff + 56 * k for k in range(count) if struct.unpack_from("<I", data, phoff + 56 * k)[0] == DYNAMIC)
    return at, struct.unpack_from("<Q", data, at + 8)[0], struct.unpack_from("<Q", data, at + 32)[0]


def patched(path, out, edits):
    """path with each (byte, form, value) of edits written, as out."""
    data = bytearray(Path(path).read_bytes())
    for at, form, value in edits:
        struct.pack_into(form, data, at, value)
    Path(out).write_bytes(data)
    return Path(out)


@unittest.skipUnless(BUILT, "a built C library and the LLVM tools")
class Loader(Held, unittest.TestCase):
    def refused(self, tools, exe, why, *how):
        return not self.program(tools, exe, *how) and why in self.said

    def cases(self, tools):
        """For each case, whether it gets its verdict."""
        hello, tmp = self.tmp / "hello", self.tmp
        data = hello.read_bytes()
        out = [self.program(tools, hello, MUSL)]
        header, off, size = dynamic(data)
        past = patched(hello, tmp / "past", [(header + 32, "<Q", size + 0x40), (header + 40, "<Q", size + 0x40)])
        out.append(self.refused(tools, past, "dynamic records", MUSL))
        relasz = next(off + i for i in range(0, size, 16) if struct.unpack_from("<Q", data, off + i)[0] == 8)
        out.append(self.refused(tools, patched(hello, tmp / "rela", [(relasz + 8, "<Q", 1 << 28)]), "dynamic records", MUSL))
        own = pin_elf.link(tmp, "own", OWN)
        (tmp / "list").write_text("_start\nf\ng\n")
        traps = ("--traps", tmp / "list")
        out.append(self.program(tools, own, *traps))
        _, addr, toff, _ = pin_elf.headers(own.read_bytes())[".text"]
        f = pin_elf.symbol(own, "f")
        g = pin_elf.added(own, tmp / "g", "g", own.read_bytes()[toff + f - addr:toff + f - addr + 3], f, toff + f - addr)
        return out + [self.refused(tools, g, "function symbol g", *traps)]

    def test_each_case_gets_its_verdict_and_each_planted_revert_is_caught(self):
        self.caught(PLANTS)


if __name__ == "__main__":
    unittest.main()
