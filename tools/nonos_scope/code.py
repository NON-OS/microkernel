# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""One built program as the listing and the graph show it: its instructions
(llvm-objdump of the pinned toolchain), its functions, who calls and jumps
where, and the kernel calls it makes with the right each needs.

A function begins at the entry, at the start of a section of code, or where a
call lands, and ends before the int3 that pads up to the next one. The gate
(the function whose syscall takes its number from the first argument) is
mk_call. A function that makes exactly one call to it with a known tag, and
no other call, takes the name libc gives that tag (N_MK_CLOCK_PAGE gives
mk_clock_page); every other function is sub_ADDR. Nothing is named by
guess."""

import bisect
import re
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

from nonos_inspect import calls as calls_, disasm, elf as elf_, rights

LIBC = "userland/libc/src"
NUMBER = re.compile(r'const N_(MK_[A-Z0-9_]+)\s*:\s*i64\s*=\s*(?:tag4\(b"(.{4})"\)|(0x[0-9A-Fa-f_]+))')
DATA = re.compile(r"\s*#\s*(0x[0-9a-f]+)\s*$")
JUMPS = tuple(m for m in disasm.BRANCHES if m != "call")


def libc_names(root):
    """{tag number: mk_name} of every N_MK_ constant libc writes."""
    out = {}
    for path in sorted((Path(root) / LIBC).rglob("*.rs")):
        for m in NUMBER.finditer(path.read_text(encoding="utf-8", errors="replace")):
            value = int.from_bytes(m.group(2).encode("latin-1"), "little") if m.group(2) else int(m.group(3).replace("_", ""), 16)
            out.setdefault(value, m.group(1).lower())
    return out


def arguments(root):
    """{tag name: [argument name]} of abi/syscalls.toml."""
    calls = tomllib.loads((Path(root) / "abi/syscalls.toml").read_text(encoding="utf-8"))
    return {name: [a.get("name", "?") for a in d.get("args", [])] for name, d in calls.get("desc", {}).items()}


def ascii_tag(value):
    """'MCPG' of 0x4750434d, or "" if the four bytes are not letters."""
    raw = value.to_bytes(8, "little").rstrip(b"\0")
    return raw.decode() if len(raw) == 4 and all(0x20 < b < 0x7F for b in raw) else ""


@dataclass
class Func:
    addr: int
    end: int                # one past its last instruction
    first: int              # index of its first instruction
    last: int               # one past the index of its last instruction
    name: str = ""

    @property
    def size(self):
        return self.end - self.addr


@dataclass
class Call:
    """One kernel call the program makes, by tag."""
    tag: int
    name: str               # MCPG
    call: str               # mk_clock_page, or the tag name where libc has none
    right: str              # the right it needs, "" for none
    granted: str            # "x" required, "o" optional, "" neither
    sites: list = field(default_factory=list)


class Code:
    def __init__(self, path, root, mk=None, env=None):
        self.path = Path(path)
        self.root = Path(root)
        self.elf = elf_.read(self.path.read_bytes())
        self.insns = disasm.run(self.path, self.root, env)
        self.addrs = [i.addr for i in self.insns]
        self.found = calls_.find(self.insns)
        self.abi = rights.abi(self.root)
        self.args = arguments(self.root)
        self.libc = libc_names(self.root)
        self.manifest = rights.manifest(mk) if mk else None
        self.sites = {s.addr: s for s in self.found.sites}
        self.loads = {s.load: s for s in self.found.sites if s.load is not None and s.tag is not None}
        self.refs = {}                                   # address: [addresses that call or jump there]
        for i in self.insns:
            if i.target is not None:
                self.refs.setdefault(i.target, []).append(i.addr)
        self.funcs = self.functions()
        self.starts = [f.addr for f in self.funcs]
        self.by_addr = {f.addr: f for f in self.funcs}
        self.name()
        self.labels = {t for i in self.insns if i.mnemonic in JUMPS and i.target is not None for t in [i.target]
                       if t not in self.by_addr}
        self.calls = self.kernel_calls()

    # functions

    def functions(self):
        code = [s for s in self.elf.code()]
        starts = {self.elf.entry} | {s.addr for s in code}
        starts |= {i.target for i in self.insns if i.mnemonic == "call" and i.target is not None}
        starts = sorted(a for a in starts if self.index(a) is not None)
        out = []
        for k, a in enumerate(starts):
            first = self.index(a)
            last = self.index(starts[k + 1]) if k + 1 < len(starts) else len(self.insns)
            while last > first + 1 and self.insns[last - 1].mnemonic == "int3":
                last -= 1
            out.append(Func(a, self.insns[last - 1].addr + self.insns[last - 1].size, first, last))
        return out

    def index(self, addr):
        """The index of the instruction at `addr`, or None."""
        k = bisect.bisect_left(self.addrs, addr)
        return k if k < len(self.addrs) and self.addrs[k] == addr else None

    def at(self, addr):
        """The index of the instruction that holds `addr`, or None."""
        k = bisect.bisect_right(self.addrs, addr) - 1
        return k if k >= 0 and addr < self.addrs[k] + self.insns[k].size else None

    def func_of(self, index):
        """The function an instruction index belongs to, or None (padding before the first)."""
        k = bisect.bisect_right([f.first for f in self.funcs], index) - 1
        return self.funcs[k] if k >= 0 else None

    def name(self):
        gates = set(self.found.gates)
        taken = {}
        for f in self.funcs:
            body = self.insns[f.first:f.last]
            if f.addr in gates:
                base = "mk_call"
            else:
                sites = [self.sites[i.addr] for i in body if i.addr in self.sites]
                others = [i for i in body if i.mnemonic == "call" and i.target not in gates]
                own = [i for i in body if i.mnemonic == "syscall"]
                one = sites[0] if len(sites) == 1 and sites[0].gate is not None else None
                base = self.libc.get(one.tag) if one is not None and one.tag is not None and not others and not own else None
            if base is None:
                f.name = f"sub_{f.addr:x}"
                continue
            taken[base] = taken.get(base, 0) + 1
            f.name = base if taken[base] == 1 else f"{base}_{taken[base]}"

    def where(self, addr):
        """name+0xoff of an address, or its hex."""
        k = self.at(addr)
        f = self.func_of(k) if k is not None else None
        if f is None or not f.addr <= addr < f.end:
            return f"{addr:x}"
        return f.name if addr == f.addr else f"{f.name}+{addr - f.addr:#x}"

    def target_name(self, addr):
        """The name a jump or call to `addr` is written with."""
        if addr in self.by_addr:
            return self.by_addr[addr].name
        if addr in self.labels:
            return f"loc_{addr:x}"
        return self.where(addr)

    def data(self, insn):
        """(operands without the address llvm-objdump notes, the address or None)."""
        m = DATA.search(insn.operands)
        return (insn.operands[:m.start()], int(m.group(1), 16)) if m else (insn.operands, None)

    def section_of(self, addr):
        s, off = self.elf.at(addr)
        return (s.name, off) if s else ("?", 0)

    # kernel calls

    def kernel_calls(self):
        out = {}
        for s in self.found.sites:
            if s.tag is None:
                continue
            c = out.get(s.tag)
            if c is None:
                name = self.abi.names.get(s.tag) or ascii_tag(s.tag) or f"{s.tag:#x}"
                every, some, _ = self.abi.gates.get(name, ([], [], []))
                words = [w for w in every if w != rights.ANY_TOKEN] + some[:1]
                right = rights.snake(words[0]) if words else ""
                bit = self.abi.bits.get(right, 0)
                granted = "" if self.manifest is None or not bit else "x" if self.manifest.required & bit else "o" if self.manifest.optional & bit else ""
                c = out[s.tag] = Call(s.tag, name, self.libc.get(s.tag, name.lower()), right, granted if right else "x")
            c.sites.append(s.addr)
        return sorted(out.values(), key=lambda c: c.call)

    def call_of(self, tag):
        return next((c for c in self.calls if c.tag == tag), None)

    def refused(self, c):
        """Whether the kernel refuses this call as the manifest stands."""
        return bool(c.right) and self.manifest is not None and c.granted != "x"
