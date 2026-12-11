#!/usr/bin/env python3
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
"""Check what a built aarch64 kernel runs before its MMU is on.

With translation off every access is Device memory, and an Apple core
refuses there what QEMU allows: exclusive and LSE atomics fault (DFSC
0x35), DC ZVA is undefined, and an SMC or HVC with nothing above hangs.

The tool disassembles the ELF with llvm-objdump and walks every path from
the entry symbol under one assumption: SCTLR_EL1.M is clear. It tracks the
known bits of each register (constants, and bit 0 of any SCTLR read, through
shifts, masks, moves and selects), so a branch on the M bit, in whatever
form the compiler emits, follows only its MMU-off side. A function that
returns a value derived from M is summarised, so its callers get the same
proof. A path ends at an SCTLR write that may set M; a write whose bit 0 is
known clear does not end it. ERET is followed to a known ELR_EL2. A state
seen too often at one instruction widens to the join of those seen there.

What it cannot prove, it reports. A path that depends on data (a node the
device tree does not have, say) may be accepted with --accept: a file of
lines `<kind> <function-substring> <reason>`. Accepted findings print as
notes with their reason.

Exit 0 with no failing finding, 1 with any, 2 on a usage or tool error.

    nonos_apple_premmu.py target/aarch64-nonos/release/nonos-kernel
"""
import argparse
import re
import shutil
import subprocess
import sys
from collections import deque

FUNC = re.compile(r"^([0-9a-f]+) <(.+)>:$")
INSN = re.compile(r"^\s*([0-9a-f]+):\s+(\S+)\s*(.*?)\s*(?://.*)?$")
TARGET = re.compile(r"0x([0-9a-f]+)(?: <([^>+]+)(?:\+0x[0-9a-f]+)?>)?")

ATOMIC = re.compile(r"^(ld|st)a?xr[bh]?$|^stl?xr[bh]?$|^ld(a)?xp$|^stl?xp$"
                    r"|^cas|^swp|^ld(add|clr|eor|set|smax|smin|umax|umin)"
                    r"|^st(add|clr|eor|set|smax|smin|umax|umin)")
FP = re.compile(r"^(f[a-z0-9]+|movi|dup|ld[1-4]r?|st[1-4]|ins|umov|smov|ext|tbl|tbx|"
                r"zip[12]|uzp[12]|trn[12]|addv|cnt|rev64|xtn2?)$")
SCTLR = re.compile(r"^sctlr_el(1|2|12)$", re.I)
IMPDEF = re.compile(r"^s3_[0-7]_c(11|15)_c[0-9]+_[0-7]$", re.I)
CALL = {"bl", "blr", "blraa", "blrab", "blraaz", "blrabz"}
RET = {"ret", "retaa", "retab"}
INDIRECT = {"br", "braa", "brab", "braaz", "brabz"}
COND = re.compile(r"^(b\.\w+|cbz|cbnz|tbz|tbnz)$")
NO_DEST = {"str", "stp", "strb", "strh", "stur", "sturb", "sturh", "stlr", "stlrb", "stlrh",
           "cmp", "cmn", "tst", "cbz", "cbnz", "tbz", "tbnz", "msr", "b", "br", "ret", "bl", "blr",
           "dc", "ic", "tlbi", "isb", "dsb", "dmb", "nop", "hint", "paciasp", "autiasp", "clrex",
           "prfm", "smc", "hvc", "svc", "eret", "wfe", "wfi", "sev", "sevl", "brk", "udf"}
PAIR_LOADS = {"ldp", "ldnp", "ldpsw", "ldxp", "ldaxp"}
STATES_PER_INSN = 6
M64 = (1 << 64) - 1

# A value is (known, bits): `known` masks the bits whose value `bits` gives.
TOP = (0, 0)


def const(v):
    return (M64, v & M64)


def width(r):
    return 32 if r.lower().startswith("w") else 64


def trunc(val, w):
    if w == 64:
        return val
    m = (1 << w) - 1
    return ((val[0] & m) | (M64 ^ m), val[1] & m)    # a W write zeroes bits 32..63


def shl(val, s, w):
    m = (1 << w) - 1
    return trunc((((val[0] << s) | ((1 << s) - 1)) & m, (val[1] << s) & m), w)


def shr(val, s, w):
    m = (1 << w) - 1
    filled = (m >> s) ^ m                             # bits shifted in are zero
    return trunc((((val[0] & m) >> s) | filled, (val[1] & m) >> s), w)


def band(a, b):
    k = ((a[0] & b[0]) | (a[0] & ~a[1]) | (b[0] & ~b[1])) & M64
    return (k, a[1] & b[1] & k)


def bor(a, b):
    k = ((a[0] & b[0]) | (a[0] & a[1]) | (b[0] & b[1])) & M64
    return (k, (a[1] | b[1]) & k)


def bxor(a, b):
    k = a[0] & b[0]
    return (k, (a[1] ^ b[1]) & k)


def join(a, b):
    k = a[0] & b[0] & ~(a[1] ^ b[1]) & M64
    return (k, a[1] & k)


def bit(val, n):
    """The value of bit n: 1, 0, or None if not known."""
    return (val[1] >> n) & 1 if (val[0] >> n) & 1 else None


def is_zero(val, w):
    m = (1 << w) - 1
    if val[1] & m:
        return False                                  # a bit known to be one
    if val[0] & m == m:
        return True
    return None


def imm(s):
    s = s.strip()
    if not s.startswith("#"):
        return None
    try:
        return int(s[1:], 0)
    except ValueError:
        return None


def shift_amount(s):
    m = re.match(r"^lsl\s+#(\w+)$", s.strip(), re.I)
    return int(m.group(1), 0) if m else None


def reg(s):
    """('x3', 3) for x3/w3, ('xzr', 31) for the zero register, else (None, None)."""
    m = re.match(r"^([xw])(\d+|zr)$", s.strip().lower())
    if not m:
        return None, None
    return m.group(0), (31 if m.group(2) == "zr" else int(m.group(2)))


def ops(text):
    out, depth, cur = [], 0, ""
    for ch in text:
        if ch in "[{":
            depth += 1
        elif ch in "]}":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def target(text):
    """The branch or address target: the last bare address, not an immediate."""
    found = [m for m in TARGET.finditer(text) if text[m.start() - 1:m.start()] != "#"]
    if not found:
        return None, None
    m = found[-1]
    return int(m.group(1), 16), m.group(2)


def disassemble(objdump, elf):
    out = subprocess.run([objdump, "-d", "--no-show-raw-insn", elf], check=True,
                         capture_output=True, text=True).stdout
    funcs, cur = {}, None
    for line in out.splitlines():
        m = FUNC.match(line)
        if m:
            cur = m.group(2)
            funcs[cur] = []
            continue
        m = INSN.match(line)
        if cur and m:
            funcs[cur].append((int(m.group(1), 16), m.group(2).lower(), m.group(3)))
    return funcs


class Analysis:
    def __init__(self, funcs):
        self.funcs = funcs
        self.index = {f: {a: i for i, (a, _, _) in enumerate(ins)} for f, ins in funcs.items()}
        self.summary, self.busy = {}, set()
        self.findings, self.indirect, self.stops, self.cleared = set(), set(), set(), set()
        self.reached, self.parent = [], {}

    def get(self, st, name):
        r, n = reg(name)
        if r is None:
            return TOP
        if r in ("xzr", "wzr"):
            return const(0)
        return st.get(n, TOP)

    def operand(self, st, s, w):
        v = imm(s)
        if v is not None:
            return trunc(const(v), w)
        return trunc(self.get(st, s), w) if reg(s)[0] else TOP

    def step(self, st, mn, o):
        """Apply one data instruction to the register state in place."""
        if mn in NO_DEST or not o:
            return
        if mn in PAIR_LOADS:
            for x in o[:2]:
                st.pop(reg(x)[1], None)
            return
        name, n = reg(o[0])
        if name is None or n == 31:
            return
        w = width(name)

        def src(i):
            return self.operand(st, o[i], w) if len(o) > i else TOP

        def src_shifted(i):
            v = src(i)
            s = shift_amount(o[i + 1]) if len(o) > i + 1 else None
            return shl(v, s, w) if s else v

        val = TOP
        if mn in ("mov", "movz") and len(o) == 2:
            val = src(1)
        elif mn == "movk" and len(o) >= 2:
            sh = shift_amount(o[2]) if len(o) > 2 else 0
            mask = 0xFFFF << (sh or 0)
            old = self.get(st, o[0])
            val = ((old[0] | mask) & M64, (old[1] & ~mask & M64) | (((imm(o[1]) or 0) << (sh or 0)) & mask))
        elif mn == "mrs" and len(o) > 1:
            val = (1, 0) if SCTLR.match(o[1]) else TOP   # the assumption: M is clear
        elif mn in ("lsl", "lsr") and len(o) == 3 and imm(o[2]) is not None:
            val = (shl if mn == "lsl" else shr)(src(1), imm(o[2]), w)
        elif mn == "ubfx" and len(o) == 4:
            val = band(shr(src(1), imm(o[2]), w), const((1 << imm(o[3])) - 1))
        elif mn == "ubfiz" and len(o) == 4:
            val = shl(band(src(1), const((1 << imm(o[3])) - 1)), imm(o[2]), w)
        elif mn in ("and", "ands") and len(o) >= 3:
            val = band(src(1), src_shifted(2))
        elif mn == "orr" and len(o) >= 3:
            val = bor(src(1), src_shifted(2))
        elif mn == "eor" and len(o) >= 3:
            val = bxor(src(1), src_shifted(2))
        elif mn in ("bic", "bics") and len(o) >= 3:
            b = src_shifted(2)
            val = band(src(1), (b[0], ~b[1] & b[0] & M64))
        elif mn == "csel" and len(o) == 4:
            val = join(src(1), src(2))
        elif mn == "adr" and len(o) == 2:
            t, _ = target(o[1])
            val = const(t) if t is not None else TOP
        val = trunc(val, w)
        if val == TOP or val[0] == 0:
            st.pop(n, None)
        else:
            st[n] = val

    def walk(self, fn, record):
        """Walk fn from its entry, nothing known. Return its callees and the
        join of x0 over its returns (None if it never returns). A call to a
        function that never returns ends the path, as the compiler assumes."""
        ins, idx = self.funcs[fn], self.index[fn]
        callees, ret = set(), None
        seen = {}
        work = deque([(0, ())])
        while work:
            i, frozen = work.popleft()
            st = dict(frozen)
            while 0 <= i < len(ins):
                key = tuple(sorted(st.items(), key=lambda kv: str(kv[0])))
                states = seen.setdefault(i, set())
                if key in states:
                    break
                if len(states) >= STATES_PER_INSN:
                    # Widen to the join of every state seen here: a bit stays
                    # known only where all of them agree, so the M bit read
                    # just before a branch is kept, and the walk still ends.
                    merged = dict(st)
                    for k in states:
                        seen_st = dict(k)
                        merged = {r: join(v, seen_st[r]) for r, v in merged.items()
                                  if r in seen_st and r != "elr" and join(v, seen_st[r])[0]}
                    st = merged
                    key = tuple(sorted(st.items(), key=lambda kv: str(kv[0])))
                    if key in states:
                        break
                states.add(key)
                addr, mn, text = ins[i]
                o = ops(text)
                if record:
                    self.check(fn, addr, mn, o, text)
                if mn == "msr" and o and SCTLR.match(o[0]) and len(o) > 1:
                    v = self.get(st, o[1])
                    shown = v[1] if v[0] == M64 else None
                    if bit(v, 0) == 0:
                        if record:
                            self.cleared.add((fn, addr, shown))
                    else:
                        if record:
                            self.stops.add((fn, addr, shown))
                        break                         # translation may be on from here
                if mn == "msr" and o and o[0].lower() == "elr_el2" and len(o) > 1:
                    v = self.get(st, o[1])
                    st["elr"] = v[1] if v[0] == M64 else None
                if mn == "eret":
                    t = st.get("elr")
                    if t in idx:
                        i, st = idx[t], {}
                        continue
                    if record:
                        self.indirect.add((fn, addr, "eret, ELR_EL2 not known"))
                    ret = TOP
                    break
                if mn in RET:
                    x0 = st.get(0, TOP)
                    ret = x0 if ret is None else join(ret, x0)
                    break
                if mn in CALL:
                    t, name = target(text)
                    kept = {k: v for k, v in st.items() if k == "elr" or (isinstance(k, int) and 19 <= k <= 28)}
                    if mn == "bl" and name:
                        callees.add(name)
                        x0 = self.ret_value(name)
                        if x0 is None:
                            break                     # the callee never returns
                        if x0 != TOP:
                            kept[0] = x0
                    elif record:
                        self.indirect.add((fn, addr, f"{mn} {text}"))
                    st = kept
                    i += 1
                    continue
                self.step(st, mn, o)
                if COND.match(mn):
                    t, name = target(text)
                    take = fall = True
                    if mn in ("cbz", "cbnz") and o:
                        z = is_zero(self.get(st, o[0]), width(o[0]))
                        if z is not None:
                            take = z if mn == "cbz" else not z
                            fall = not take
                    elif mn in ("tbz", "tbnz") and len(o) > 1 and imm(o[1]) is not None:
                        b = bit(self.get(st, o[0]), imm(o[1]))
                        if b is not None:
                            take = (b == 0) if mn == "tbz" else (b == 1)
                            fall = not take
                    if take and t is not None:
                        if t in idx:
                            work.append((idx[t], tuple(st.items())))
                        elif name:
                            callees.add(name)         # a conditional tail call
                    if not fall:
                        break
                    i += 1
                    continue
                if mn == "b":
                    t, name = target(text)
                    if t in idx:
                        i = idx[t]
                        continue
                    if name:
                        callees.add(name)             # a tail call
                        x0 = self.ret_value(name)
                        if x0 is not None:
                            ret = x0 if ret is None else join(ret, x0)
                    break
                if mn in INDIRECT:
                    if record:
                        self.indirect.add((fn, addr, f"{mn} {text}"))
                    ret = TOP                         # may lead to a return
                    break
                if mn in ("udf", "brk"):
                    break
                i += 1
        return callees, ret

    def ret_value(self, fn):
        """x0 as fn returns it, TOP if not known, None if fn never returns."""
        if fn not in self.funcs:
            return TOP
        if fn not in self.summary:
            if fn in self.busy:
                return TOP                            # recursion: assume it returns
            self.busy.add(fn)
            _, ret = self.walk(fn, record=False)
            self.busy.discard(fn)
            self.summary[fn] = ret
        return self.summary[fn]

    def check(self, fn, addr, mn, o, text):
        what = None
        if ATOMIC.match(mn):
            what = "atomic"
        elif mn == "dc" and o and o[0].lower() == "zva":
            what = "dc-zva"
        elif mn in ("smc", "hvc"):
            what = mn
        elif FP.match(mn):
            what = "fp-simd"
        elif mn in ("mrs", "msr") and any(IMPDEF.match(x) for x in o):
            what = "impdef-sysreg"
        if what:
            self.findings.add((what, fn, addr, f"{mn} {text}".strip()))

    def run(self, roots):
        work = deque((r, None) for r in roots)
        done = set()
        while work:
            fn, parent = work.popleft()
            if fn in done or fn not in self.funcs:
                continue
            done.add(fn)
            self.parent[fn] = parent
            self.reached.append(fn)
            callees, _ = self.walk(fn, record=True)
            for c in sorted(callees):
                work.append((c, fn))

    def chain(self, fn):
        out = []
        while fn is not None and len(out) < 10:
            out.append(short(fn))
            fn = self.parent.get(fn)
        return " <- ".join(out)


def short(sym):
    """Enough of a v0 Rust symbol to read: its last few path segments."""
    if not sym.startswith("_R"):
        return sym
    out, pos = [], 0
    for m in re.finditer(r"\d+", sym):
        if m.start() < pos:
            continue
        n = int(m.group(0))
        s = sym[m.end():m.end() + n]
        if n and len(s) == n and re.match(r"^[A-Za-z_][A-Za-z0-9_]*$", s):
            out.append(s)
            pos = m.end() + n
    return "::".join(out[-4:]) if out else sym


def load_accepts(path):
    rules = []
    if not path:
        return rules
    with open(path) as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split(None, 2)
            if len(parts) < 3:
                raise ValueError(f"{path}: want `<kind> <function-substring> <reason>`: {line}")
            rules.append(tuple(parts))
    return rules


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("elf")
    p.add_argument("--entry", default="_start", help="symbol(s) to walk from, comma separated")
    p.add_argument("--objdump", default=shutil.which("llvm-objdump") or "llvm-objdump")
    p.add_argument("--allow", default="impdef-sysreg",
                   help="finding kinds reported but never failing, comma separated")
    p.add_argument("--accept", help="file of accepted findings: `<kind> <function-substring> <reason>`")
    p.add_argument("-v", "--verbose", action="store_true", help="also list every function reached")
    a = p.parse_args()
    try:
        funcs = disassemble(a.objdump, a.elf)
        accepts = load_accepts(a.accept)
    except (OSError, ValueError, subprocess.CalledProcessError) as e:
        print(f"premmu: {e}", file=sys.stderr)
        return 2
    roots = [r for r in a.entry.split(",") if r]
    missing = [r for r in roots if r not in funcs]
    if missing:
        print(f"premmu: entry symbol(s) not found: {', '.join(missing)}", file=sys.stderr)
        return 2
    an = Analysis(funcs)
    an.run(roots)
    allow = {k for k in a.allow.split(",") if k}

    def accepted(kind, fn):
        for k, sub, why in accepts:
            if k == kind and sub in fn:
                return why
        return None

    print(f"premmu: {len(an.reached)} functions can run before SCTLR.M is set")
    for fn, addr, v in sorted(an.stops, key=lambda x: x[1]):
        print(f"stop  {addr:#x} SCTLR write, value {f'{v:#x}' if v is not None else 'not known'}, in {short(fn)}")
    for fn, addr, v in sorted(an.cleared, key=lambda x: x[1]):
        print(f"pass  {addr:#x} SCTLR write with M clear{f' ({v:#x})' if v is not None else ''}, in {short(fn)}")
    groups = {}
    for kind, fn, addr, insn in an.findings:
        groups.setdefault((kind, fn), []).append((addr, insn))
    fails = 0
    for (kind, fn), hits in sorted(groups.items(), key=lambda g: (g[0][0] in allow, min(g[1])[0])):
        hits.sort()
        why = accepted(kind, fn)
        tag = "note" if kind in allow or why else "FAIL"
        if tag == "FAIL":
            fails += len(hits)
        print(f"{tag}  {kind:13} {len(hits):2}x first {hits[0][0]:#x} {hits[0][1]:28} in {short(fn)}"
              + (f"  [accepted: {why}]" if why else ""))
        if tag == "FAIL":
            print(f"      via {an.chain(fn)}")
    for fn, addr, insn in sorted(an.indirect, key=lambda x: x[1]):
        print(f"note  indirect      {addr:#x} {insn:28} in {short(fn)} (not followed)")
    if a.verbose:
        for fn in an.reached:
            print(f"reach {short(fn)}")
    if not an.stops:
        print("premmu: warning: reached no SCTLR write that may set M")
    print(f"premmu: {fails} failing instruction(s) in "
          f"{sum(1 for (k, f) in groups if k not in allow and not accepted(k, f))} function(s)")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
