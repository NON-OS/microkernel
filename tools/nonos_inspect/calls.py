# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every kernel call a binary can make, read from its instructions. A
`syscall` whose number comes from the first argument (mov rax, rdi) is a
gate, and each call to it is a site; a `syscall` with the number loaded in
front of it is a site of its own. A site's tag is the number its block
loads as an immediate; anything else is an unknown site, with its address,
and is never guessed."""

from dataclasses import dataclass, field

FIRST = ("rdi", "edi", "di", "dil")
NUMBER = ("rax", "eax", "ax", "al")
READS_ONLY = ("cmp", "test", "push", "bt", "nop")


@dataclass(frozen=True)
class Site:
    addr: int               # the call to a gate, or the syscall itself
    tag: int = None         # None where the number is no immediate
    load: int = None        # the instruction that loads it
    why: str = ""           # for an unknown site: what loads it instead
    gate: int = None        # the gate called, None for a syscall of its own


@dataclass
class Calls:
    syscalls: list = field(default_factory=list)    # addresses of syscall instructions
    gates: list = field(default_factory=list)       # entry addresses of the gates
    sites: list = field(default_factory=list)

    @property
    def unknown(self):
        return [s for s in self.sites if s.tag is None]


def targets(insns):
    """The addresses a jump goes to: each begins a block."""
    return {i.target for i in insns if i.target is not None and i.mnemonic != "call"}


def writes(insn, regs):
    """Whether an instruction writes one of `regs` as its first operand."""
    if insn.mnemonic in READS_ONLY or not insn.operands:
        return False
    return insn.operands.split(",")[0].strip() in regs


def immediate(insn):
    """The number an instruction puts in its first operand, or None."""
    parts = [p.strip() for p in insn.operands.split(",")]
    if insn.mnemonic in ("mov", "movabs") and len(parts) == 2:
        try:
            return int(parts[1], 0) & 0xFFFFFFFFFFFFFFFF
        except ValueError:
            return None
    if insn.mnemonic == "xor" and len(parts) == 2 and parts[0] == parts[1]:
        return 0
    return None


def back(insns, at, starts):
    """The instructions of the block that ends before index `at`, last first:
    back to a jump, call or return, or to the start of a block."""
    out = []
    if at < len(insns) and insns[at].addr in starts:
        return out          # a jump lands on it: nothing before it is sure to have run
    i = at - 1
    while i >= 0:
        insn = insns[i]
        if insn.branch or insn.mnemonic in ("syscall", "int3", "ud2", "hlt"):
            break
        out.append(insn)
        if insn.addr in starts:
            break
        i -= 1
    return out


def loaded(block, regs):
    """(tag or None, the loading instruction or None, why) of the last write to `regs`."""
    for insn in block:
        if writes(insn, regs):
            value = immediate(insn)
            if value is None:
                return None, insn.addr, f"{insn.mnemonic} {insn.operands}"
            return value, insn.addr, ""
    return None, None, "no load in its block"


def find(insns):
    """The Calls of a list of instructions."""
    out, starts = Calls(), targets(insns)
    for k, insn in enumerate(insns):
        if insn.mnemonic != "syscall":
            continue
        out.syscalls.append(insn.addr)
        block = back(insns, k, starts)
        src = next((i for i in block if writes(i, NUMBER)), None)
        if src is not None and src.operands.replace(" ", "") in ("rax,rdi", "eax,edi"):
            # A gate: its entry is the first instruction of the block.
            entry = block[-1].addr if block else insn.addr
            out.gates.append(entry)
            continue
        tag, load, why = loaded(block, NUMBER)
        out.sites.append(Site(insn.addr, tag, load, why))
    for k, insn in enumerate(insns):
        if insn.mnemonic in ("call", "jmp") and insn.target in out.gates:
            tag, load, why = loaded(back(insns, k, starts), FIRST)
            out.sites.append(Site(insn.addr, tag, load, why, insn.target))
    out.sites.sort(key=lambda s: s.addr)
    return out
