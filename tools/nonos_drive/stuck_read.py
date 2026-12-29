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

"""What each CPU stood in when a row stopped: the registers QEMU wrote to
stuck.txt (dump.py), read against the kernel ELF of the image. For every
CPU, the function and file:line its RIP is in, whether it runs with
interrupts on, halts or spins on `pause`, and every register that points
into a kernel static: a CPU spinning on a lock holds the lock's address in
a register, so a static there names the lock.

    python3 tools/nonos_drive/stuck_read.py stuck.txt kernel.elf

A user RIP, from a [STUCK] line, read against a capsule ELF of the image,
whose load base is found from the entry the [SPAWN] line of that capsule
printed:

    python3 tools/nonos_drive/stuck_read.py rip capsule.elf ENTRY RIP...
"""

import bisect
import re
import struct
import subprocess
import sys

REG = re.compile(r"\b([A-Z][A-Z0-9]*)=([0-9a-fA-F]+)\b")
CPU = re.compile(r"^CPU#(\d+)")
CODE = re.compile(r"^== cpu (\d+): x/16i \$pc")
IF_BIT = 1 << 9
TEXT = set("tTwW")
DATA = set("dDbBrRvV")
GENERAL = ("RAX", "RBX", "RCX", "RDX", "RSI", "RDI", "RBP", "R8", "R9", "R10",
           "R11", "R12", "R13", "R14", "R15")


def cpus(text):
    """{cpu: {"regs": {name: int}, "code": [lines]}} from stuck.txt."""
    out, cur, code = {}, None, None
    for line in text.splitlines():
        if line.startswith("== "):
            cur = None
            m = CODE.match(line)
            code = int(m.group(1)) if m else None
            if code is not None:
                out.setdefault(code, {"regs": {}, "code": []})
            continue
        m = CPU.match(line)
        if m:
            cur, code = int(m.group(1)), None
            out.setdefault(cur, {"regs": {}, "code": []})
            line = line[m.end():]
        if cur is not None:
            for name, value in REG.findall(line):
                out[cur]["regs"].setdefault(name, int(value, 16))
        elif code is not None and line.strip():
            out[code]["code"].append(line.strip())
    return out


class Symbols:
    """The ELF's symbols, as `nm -n -C` lists them: `lines` is that text."""

    def __init__(self, lines):
        rows = []
        for line in lines.splitlines():
            parts = line.split(None, 2)
            if len(parts) == 3 and len(parts[1]) == 1:
                try:
                    rows.append((int(parts[0], 16), parts[1], parts[2]))
                except ValueError:
                    continue
        rows.sort()
        self.rows = rows
        self.addrs = [r[0] for r in rows]

    def at(self, addr, kinds):
        """The symbol of a kind in `kinds` at or below `addr`, and the offset."""
        i = bisect.bisect_right(self.addrs, addr) - 1
        while i >= 0:
            a, kind, name = self.rows[i]
            if kind in kinds:
                return name, addr - a
            i -= 1
        return None


def nm(elf):
    return subprocess.run(["nm", "-n", "-C", "--defined-only", elf], check=True,
                          capture_output=True, text=True).stdout


def addr2line(elf, addr):
    """file:line of `addr`, or None."""
    out = subprocess.run(["addr2line", "-e", elf, "-C", hex(addr)],
                         capture_output=True, text=True).stdout.strip()
    return None if not out or out.startswith("??") else out


def flags(regs, code):
    """What the CPU is doing, in words."""
    said = []
    if "CPL" in regs:
        said.append(f"CPL {regs['CPL']}")
    rfl = regs.get("RFL")
    if rfl is not None:
        said.append("interrupts on" if rfl & IF_BIT else "interrupts OFF")
    if regs.get("HLT") == 1:
        said.append("halted")
    if any(re.search(r"\bpause\b", c) for c in code[:4]):
        said.append("spinning on pause")
    return said


def statics(regs, symbols):
    """Registers pointing into a kernel static: `REG=name+off`."""
    out = []
    for name in GENERAL:
        value = regs.get(name)
        if value is None or value < 0xFFFF800000000000:
            continue
        hit = symbols.at(value, DATA)
        if hit and hit[1] < 0x1000:
            out.append(f"{name}={hit[0]}+{hit[1]:#x}")
    return out


def report(text, symbols, where=lambda _addr: None):
    """One line per CPU."""
    lines = []
    for cpu, state in sorted(cpus(text).items()):
        regs, code = state["regs"], state["code"]
        rip = regs.get("RIP")
        if rip is None:
            lines.append(f"cpu {cpu}: no registers")
            continue
        hit = symbols.at(rip, TEXT)
        fn = f"{hit[0]}+{hit[1]:#x}" if hit else "outside the kernel"
        place = where(rip)
        head = f"cpu {cpu}: RIP {rip:#x} {fn}" + (f" ({place})" if place else "")
        rest = flags(regs, code) + statics(regs, symbols)
        lines.append(head + ("; " + ", ".join(rest) if rest else ""))
    return lines


ET_DYN = 3


def elf_entry(head):
    """The ELF type and entry of an ELF64 header."""
    if head[:4] != b"\x7fELF" or head[4] != 2:
        raise ValueError("not an ELF64 file")
    e_type, = struct.unpack_from("<H", head, 16)
    entry, = struct.unpack_from("<Q", head, 24)
    return e_type, entry


def load_base(head, spawned_entry):
    """Where a capsule was loaded: nothing to add for a fixed one, the
    entry's move for one that is position independent."""
    e_type, entry = elf_entry(head)
    return spawned_entry - entry if e_type == ET_DYN else 0


def rip_lines(head, symbols, spawned_entry, rips, where=lambda _addr: None):
    """One line per user RIP: the function it is in and its source line."""
    base = load_base(head, spawned_entry)
    out = []
    for rip in rips:
        at = rip - base
        hit = symbols.at(at, TEXT)
        fn = f"{hit[0]}+{hit[1]:#x}" if hit else "outside the capsule"
        place = where(at)
        out.append(f"{rip:#x}: {fn}" + (f" ({place})" if place else ""))
    return out


def main(argv):
    if len(argv) >= 5 and argv[1] == "rip":
        elf = argv[2]
        with open(elf, "rb") as f:
            head = f.read(64)
        rips = [int(r, 16) for r in argv[4:]]
        for line in rip_lines(head, Symbols(nm(elf)), int(argv[3], 16), rips,
                              lambda a: addr2line(elf, a)):
            print(line)
        return 0
    if len(argv) != 3:
        print(__doc__.strip().splitlines()[-1].strip(), file=sys.stderr)
        return 2
    stuck, elf = argv[1], argv[2]
    with open(stuck, encoding="utf-8", errors="replace") as f:
        text = f.read()
    for line in report(text, Symbols(nm(elf)), lambda a: addr2line(elf, a)):
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
