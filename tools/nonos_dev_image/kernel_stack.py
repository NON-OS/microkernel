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

"""The deepest kernel stack each syscall can take, read from the x86_64
kernel ELF, against the stack each task has (KERNEL_STACK_SIZE,
src/process/userspace/constants.rs). A syscall runs on the task's own
kernel stack, and so does an interrupt taken in it: the IRQ gates are IST 0
(src/arch/x86_64/idt/ops/init_irqs.rs), and the deepest of them is held in
reserve on top of every syscall path.

A function's frame is its return address and what its prologue takes, the
pushes and subs from rsp up to its first call, return or unconditional jump,
stack probes included. A path is a chain of direct calls and tail jumps from
`syscall_entry_asm`. A path stops at a switch to another task's stack and at
the panic and out-of-memory ends, which never return to the caller; an
interrupt path stops at a process end too, which only a gate from user mode
takes, on an empty stack. What a path cannot see is said by name: a syscall
no direct call reaches, and one whose calls go on through an indirect call
or back into themselves.
"""

import bisect
import re
from pathlib import Path
import shutil
import subprocess
from collections import defaultdict

# Where the tree says the stack's size: KERNEL_STACK_SIZE, its value on
# x86_64 the branch other than aarch64's, or the one value.
CONSTANTS = "src/process/userspace/constants.rs"
SIZE = re.compile(r"pub const KERNEL_STACK_SIZE: usize =\s*"
                  r"(?:if cfg!\(target_arch = \"aarch64\"\) \{ [^}]* \} else \{ ([^}]*) \}|([^;]*));")
# What an interrupt in kernel mode pushes before its gate runs (ss, rsp,
# rflags, cs, rip) and the 16-byte alignment the gate may add.
HW_FRAME = 5 * 8 + 8
# What each syscall must leave under it, with the interrupt on top.
LEFT = 4 * 1024
ENTRY = "syscall_entry_asm"
# Ends no path is followed past.
ENDS = re.compile(r"panic|oom|alloc_error|zerostate|unwrap_failed|expect_failed|switch_to_process")
# A process ends from a gate taken in user mode only.
USER_ONLY = re.compile(r"7process4exit")
# Gates on stacks of their own (IST, src/arch/x86_64/idt/ops/init_exceptions.rs).
OWN_STACK = re.compile(r"^(nmi|mc|df|db|page_fault|gpf)_trampoline$")
SYSCALL = re.compile(r"7syscall.*sys_[a-z0-9_]+$")

INS = re.compile(r"^([0-9a-f]+):\s+(\S+)\s*(.*)$")
TGT = re.compile(r"^(?:0x)?([0-9a-f]+) <")
# AT&T mnemonics as GNU objdump prints them; LLVM adds the size suffix.
SUFFIXED = {"pushq": "push", "pushfq": "pushf", "subq": "sub", "callq": "call", "retq": "ret", "jmpq": "jmp"}


def stack_of(tree):
    """The bytes of the x86_64 kernel stack of each task in `tree`."""
    m = SIZE.search((Path(tree) / CONSTANTS).read_text())
    if not m:
        raise LookupError(f"{CONSTANTS} names no KERNEL_STACK_SIZE this reads")
    value = 1
    for factor in (m.group(1) or m.group(2)).split("*"):
        value *= int(factor.strip().replace("_", ""), 0)
    return value


def symbols(text):
    """(starts, names) of the text symbols of `nm -S -n` output, sorted."""
    starts, names = [], []
    for line in text.splitlines():
        parts = line.split()
        if len(parts) == 3:
            parts = [parts[0], "0", parts[1], parts[2]]
        if len(parts) != 4 or parts[2] not in ("t", "T", "w", "W"):
            continue
        starts.append(int(parts[0], 16))
        names.append(parts[3])
    return starts, names


class Kernel:
    """The frames, direct callees and indirect callers of a kernel."""

    def __init__(self, own, calls, blind):
        self.own, self.calls, self.blind = own, calls, blind


def graph(starts, names, disassembly):
    """The Kernel of `objdump -d` AT&T text."""
    pushes, subs, calls, open_ = defaultdict(int), defaultdict(int), defaultdict(set), {}
    blind = set()
    for line in disassembly.splitlines():
        m = INS.match(line.strip())
        if not m:
            continue
        addr, op = int(m.group(1), 16), SUFFIXED.get(m.group(2), m.group(2))
        args = m.group(3).split("#")[0].replace(", ", ",").strip()
        i = bisect.bisect_right(starts, addr) - 1
        if i < 0:
            continue
        f = names[i]
        if open_.setdefault(f, True):
            if op in ("push", "pushf"):
                pushes[f] += 8
            elif op == "sub" and args.startswith("$") and args.endswith(",%rsp"):
                subs[f] += int(args[1:-5], 16)
            elif op.startswith(("call", "ret", "iret", "jmp")):
                open_[f] = False
        if op.startswith("call") and args.startswith("*"):
            blind.add(f)
        if op.startswith(("call", "jmp")):
            t = TGT.match(args)
            if t:
                j = bisect.bisect_right(starts, int(t.group(1), 16)) - 1
                if j >= 0 and names[j] != f and starts[j] == int(t.group(1), 16):
                    calls[f].add(names[j])
    return Kernel({n: 8 + pushes[n] + subs[n] for n in names}, calls, blind)


def deepest(k, root, stop):
    """(bytes, path) of the deepest chain from `root`, `stop` not entered."""
    memo, on = {}, set()

    def go(f):
        if f in memo:
            return memo[f]
        if f in on:
            return 0, []
        on.add(f)
        best = (0, [])
        for c in k.calls.get(f, ()):
            if not stop(c):
                best = max(best, go(c), key=lambda b: b[0])
        on.discard(f)
        memo[f] = (k.own.get(f, 8) + best[0], [f] + best[1])
        return memo[f]

    return go(root)


def reaching(k, root, target, stop):
    """The deepest chain from `root` to `target`, or None."""
    memo, on = {}, set()

    def go(f):
        if f == target:
            return k.own.get(f, 8), [f]
        if f in memo:
            return memo[f]
        if f in on:
            return None
        on.add(f)
        best = None
        for c in k.calls.get(f, ()):
            if stop(c):
                continue
            r = go(c)
            if r and (best is None or r[0] > best[0]):
                best = r
        on.discard(f)
        memo[f] = None if best is None else (k.own.get(f, 8) + best[0], [f] + best[1])
        return memo[f]

    return go(root)


def blind_spots(k, root, stop):
    """What the paths from `root` cannot follow: the first function with an
    indirect call, and the first a call chain comes back into, or None."""
    seen, on, found = set(), [], {"indirect": None, "recursion": None}

    def go(f):
        if f in on:
            found["recursion"] = found["recursion"] or f
            return
        if f in seen:
            return
        seen.add(f)
        if f in k.blind:
            found["indirect"] = found["indirect"] or f
        on.append(f)
        for c in sorted(k.calls.get(f, ())):
            if not stop(c):
                go(c)
        on.pop()

    go(root)
    return found


def reserve(k):
    """(bytes, gate) of the deepest interrupt a syscall can take."""
    stop = lambda n: bool(ENDS.search(n) or USER_ONLY.search(n))  # noqa: E731
    gates = [n for n in k.own if n.endswith("_trampoline") and not OWN_STACK.match(n)]
    if not gates:
        return HW_FRAME, None
    depth, gate = max((deepest(k, g, stop)[0], g) for g in gates)
    return HW_FRAME + depth, gate


def measure(k, stack):
    """([(left, depth, syscall, path)] worst first, the syscalls no direct
    call reaches, and (reserve, gate)), on a stack of `stack` bytes."""
    stop = lambda n: bool(ENDS.search(n))  # noqa: E731
    extra, gate = reserve(k)
    rows, unreached = [], []
    for root in sorted(n for n in k.own if SYSCALL.search(n)):
        into = reaching(k, ENTRY, root, stop)
        if into is None:
            unreached.append(root)
            continue
        below, tail = deepest(k, root, stop)
        depth = into[0] - k.own.get(root, 8) + below
        rows.append((stack - depth - extra, depth, root, into[1][:-1] + tail))
    rows.sort()
    return rows, unreached, (extra, gate)


def tools():
    """The symbol and disassembly commands: LLVM's, as the dev shell carries
    them (tools/nix/shell.nix), else binutils'."""
    if shutil.which("llvm-objdump") and shutil.which("llvm-nm"):
        return (["llvm-nm", "-S", "-n", "--defined-only"],
                ["llvm-objdump", "-d", "--no-show-raw-insn", "--x86-asm-syntax=att", "-j", ".text"])
    return (["nm", "-S", "-n", "--defined-only"], ["objdump", "-d", "--no-show-raw-insn", "-M", "att", "-j", ".text"])


def read(elf):
    """The Kernel of the ELF at `elf`."""
    nm_cmd, dis_cmd = tools()
    nm = subprocess.run(nm_cmd + [str(elf)], check=True, capture_output=True, text=True).stdout
    dis = subprocess.run(dis_cmd + [str(elf)], check=True, capture_output=True, text=True).stdout
    starts, names = symbols(nm)
    return graph(starts, names, dis)


def refusal(k, stack):
    """Why a syscall of the kernel may run off a stack of `stack` bytes, or None."""
    rows, _, (extra, gate) = measure(k, stack)
    short = [r for r in rows if r[0] < LEFT]
    if not short:
        return None
    left, depth, root, _ = short[0]
    return (f"{root} leaves {left} bytes of the kernel stack of {stack}, under the {LEFT} each "
            f"syscall must: {depth} bytes of its own and {extra} held for {gate} in it "
            f"(tools/nonos_dev_image/kernel_stack.py)")


def say(k, stack):
    """The lines of the measure on a stack of `stack` bytes: the reserve, the
    deepest syscall, and each syscall a path cannot see whole, by name."""
    rows, unreached, (extra, gate) = measure(k, stack)
    stop = lambda n: bool(ENDS.search(n))  # noqa: E731
    lines = [f"kernel stack {stack} bytes, {extra} held for an interrupt ({gate})"]
    if rows:
        left, depth, root, _ = rows[0]
        lines.append(f"deepest {root}: {depth} bytes, {left} left, of {len(rows)} syscalls")
    lines += [f"unbounded {root}: no direct call reaches it" for root in unreached]
    for _, _, root, _ in rows:
        spots = blind_spots(k, root, stop)
        if spots["indirect"]:
            lines.append(f"unbounded {root}: an indirect call in {spots['indirect']}")
        if spots["recursion"]:
            lines.append(f"unbounded {root}: recursion through {spots['recursion']}")
    return lines
