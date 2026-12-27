# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Screen 2, listing: the instructions of one built program. On the left its
functions, in the middle the code with a head line for each function and a
label where a jump lands, the bytes of the cursor's instruction below it; on
the right every kernel call with the right it needs, the manifest and the
segments."""

from nonos_inspect import disasm, elf as elf_

from . import bars
from .code import Code

LEFT, RIGHT = 30, 35
SHOWN_XREFS = 2


class Listing:
    """The state of the listing of one program; `why` is set when there is no code to show."""

    def __init__(self, tree, program):
        self.tree, self.program = tree, program
        self.code, self.why = None, None
        self.at = 0                     # the instruction index under the cursor
        self.top = 0                    # the first line shown
        self.ftop = 0                   # the first function shown on the left
        self.history = []
        self.xrefs = None               # [address] the left pane lists instead of the functions
        self.xi = 0
        path = tree.built(program)
        if path is None:
            self.why = ("not built", tree.build_command(program))
            return
        try:
            self.code = Code(path, tree.root, tree.manifest(program), tree.env)
        except disasm.Missing:
            self.why = ("llvm-objdump  not installed", f"rustup component add llvm-tools-preview --toolchain {disasm.channel(tree.root)}")
            return
        except (elf_.ElfError, RuntimeError, OSError) as e:
            self.why = ("unreadable", str(e).splitlines()[0][:120] if str(e) else type(e).__name__)
            return
        self.lines = lines(self.code)
        self.line_of = {v: n for n, (kind, v) in enumerate(self.lines) if kind == "insn"}
        self.order = [v for kind, v in self.lines if kind == "insn"]
        self.pos = {k: n for n, k in enumerate(self.order)}
        self.at = self.order[0] if self.order else 0
        entry = self.code.index(self.code.elf.entry)
        if entry in self.pos:
            self.at = entry

    # where the cursor is

    def func(self):
        return self.code.func_of(self.at) if self.code else None

    def go(self, index, remember=True):
        """Move to an instruction shown in the listing."""
        if index not in self.pos:
            return False
        if remember and index != self.at:
            self.history.append(self.at)
        self.at = index
        return True

    def find(self, text):
        """The instruction index of a function name, a name+0xoff, a loc_ label or an address."""
        c = self.code
        word = text.strip()
        base, _, off = word.partition("+")
        f = next((f for f in c.funcs if f.name == base), None)
        try:
            if f is not None:
                addr = f.addr + (int(off, 16) if off else 0)
            elif base.startswith("loc_") or base.startswith("sub_"):
                addr = int(base[4:], 16)
            else:
                addr = int(base, 16)
        except ValueError:
            return None
        k = c.at(addr)
        return k if k in self.pos else None

    def callers(self):
        """The addresses that call or jump to the cursor's instruction, else to its function."""
        here = self.code.insns[self.at].addr
        if self.code.refs.get(here):
            return here, self.code.refs[here]
        f = self.func()
        return (f.addr, self.code.refs.get(f.addr, [])) if f else (here, [])

    # keys

    def press(self, key, app):
        """True when the key was one of the listing's."""
        if self.code is None:
            if key == "esc":
                app.screen = "caps"
            return key == "esc"
        if self.xrefs is not None:
            if key in ("down", "j", "up", "k"):
                self.xi = max(0, min(len(self.xrefs) - 1, self.xi + (1 if key in ("down", "j") else -1)))
            elif key == "enter" and self.xrefs:
                self.go(self.code.at(self.xrefs[self.xi]))
                self.xrefs = None
            elif key in ("esc", "x"):
                self.xrefs = None
            else:
                return False
            return True
        step = {"down": 1, "j": 1, "up": -1, "k": -1, "pgdn": 20, "pgup": -20}
        if key in step:
            n = max(0, min(len(self.order) - 1, self.pos[self.at] + step[key]))
            self.at = self.order[n]
        elif key in ("home",):
            self.at = self.order[0]
        elif key in ("end", "G"):
            self.at = self.order[-1]
        elif key == "enter":
            t = self.code.insns[self.at].target
            k = self.code.index(t) if t is not None else None
            if not self.go(k):
                app.say("no target" if t is None else f"{t:x} not code", True)
        elif key == "x":
            addr, refs = self.callers()
            if refs:
                self.xrefs, self.xi = sorted(refs), 0
            else:
                app.say(f"no xrefs {self.code.where(addr)}", True)
        elif key == "esc":
            if self.history:
                self.at = self.history.pop()
            else:
                app.screen = "caps"
        else:
            return False
        return True

    def jump(self, text, app):
        text = text.strip()
        k = self.find(text)
        if k is None:
            app.say(f"no {text}", True)
        else:
            self.go(k)


def lines(code):
    """[(kind, value)]: a gap and a head before each function, a label where a jump lands, each instruction."""
    out = []
    for f in code.funcs:
        if out:
            out.append(("gap", None))
        out.append(("head", f))
        for k in range(f.first, f.last):
            if code.insns[k].addr in code.labels:
                out.append(("label", code.insns[k].addr))
            out.append(("insn", k))
    return out


# drawing

def put(cv, x, y, parts, width, bold=False):
    """Write [(text, role)] from x, cut at `width` with …; returns the cell after the last."""
    end = x + width
    for text, role in parts:
        if x >= end:
            break
        room = end - x
        if len(text) > room:
            text = text[:max(room - 1, 0)] + "…"
        cv.put(x, y, text, role, bold)
        x += len(text)
    return x


def xrefs_parts(code, refs):
    words = [code.where(a) for a in sorted(refs)[:SHOWN_XREFS]]
    more = len(refs) - len(words)
    return [("xrefs ", "dim"), ("  ".join(words), "text")] + ([(f"  +{more} more", "dim")] if more > 0 else [])


def insn_parts(code, k, nbytes):
    """The parts of one instruction line after its address."""
    i = code.insns[k]
    raw = " ".join(f"{b:02x}" for b in i.raw[:nbytes]) + ("+" if len(i.raw) > nbytes else "")
    parts = [(raw.ljust(nbytes * 3 + 1), "dim")] if nbytes else []
    loud = i.mnemonic in ("call", "syscall") or i.mnemonic.startswith("ret")
    parts.append((i.mnemonic.ljust(8), "white" if loud else "text"))
    ops, data = code.data(i)
    if i.target is not None:
        parts.append((code.target_name(i.target), "white" if i.mnemonic == "call" else "text"))
    else:
        parts.append((ops, "text"))
    site, load = code.sites.get(i.addr), code.loads.get(i.addr)
    if site is not None and site.tag is not None:
        c = code.call_of(site.tag)
        args = code.args.get(c.name, [])
        parts += [("   ; ", "dim"), (c.name, "accent")]
        if code.refused(c):
            parts.append((f" {c.right.lower()} EPERM", "amber"))
        parts.append((f" {c.call}({', '.join(args)})", "dim"))
    elif site is not None:
        parts += [("   ; ", "dim"), ("? ", "accent"), (site.why, "dim")]
    elif load is not None:
        parts += [("   ; ", "dim"), (code.call_of(load.tag).name, "accent")]
    elif i.mnemonic == "syscall" and code.func_of(k) and code.func_of(k).addr in code.found.gates:
        parts += [("   ; rax = rdi", "dim")]
    elif data is not None:
        name, off = code.section_of(data)
        parts += [(f"   ; {data:x} {name}+{off:#x}", "dim")]
    return parts


def geometry(w, h):
    """(x of the middle, its width, x of the right pane or None, rows of hex)."""
    left = LEFT if w >= 100 else 0
    right = w - RIGHT if w >= 150 else None
    mid_x = left + (1 if left else 0)
    mid_w = (right - 1 if right else w) - mid_x
    hexrows = max(2, min(6, (h - 2) // 6))
    return mid_x, mid_w, right, hexrows


def draw(cv, app):
    lst = app.listing
    tree = app.tree
    f = lst.func()
    bars.top(cv, "listing  " + lst.program.name + (f"  {f.name}" if f else ""),
             [tree.version, app.name + ("*" if app.unsaved else ""), tree.arch])
    if lst.code is None:
        cv.put(2, 2, lst.program.name, "white")
        cv.put(2, 3, lst.why[0], "text")
        cv.put(2, 4, lst.why[1], "white")
        bars.bottom(cv, app, "-")
        return
    code = lst.code
    mid_x, mid_w, right, hexrows = geometry(cv.w, cv.h)
    body = cv.h - 2 - hexrows - 1
    if mid_x:
        left_pane(cv, lst, body + hexrows + 1)
        for y in range(1, cv.h - 1):
            cv.put(mid_x - 1, y, "│", "dim")
    if right is not None:
        for y in range(1, cv.h - 1):
            cv.put(right - 1, y, "│", "dim")
        right_pane(cv, code, right, cv.h - 2)
    middle(cv, lst, mid_x, mid_w, body)
    hexview(cv, code, lst.at, mid_x, 1 + body, mid_w, hexrows + 1)
    i = code.insns[lst.at]
    name, off = code.section_of(i.addr)
    fo = code.elf.file_offset(i.addr)
    bars.bottom(cv, app, f"{name}+{off:#x}  file {fo:#x}  {len(code.insns)} insns  {len(code.funcs)} functions  "
                         f"{len(code.found.sites)} sites" if fo is not None else f"{name}+{off:#x}")


def middle(cv, lst, x, w, rows):
    code = lst.code
    line = lst.line_of[lst.at]
    if line < lst.top or line >= lst.top + rows:
        lst.top = max(0, line - rows // 3)
    lst.top = max(0, min(lst.top, max(0, len(lst.lines) - rows)))
    nbytes = 8 if w >= 80 else 6 if w >= 66 else 0
    for n, (kind, v) in enumerate(lst.lines[lst.top:lst.top + rows]):
        y = 1 + n
        if kind == "head":
            put(cv, x + 1, y, [(v.name, "white"), (f"  {v.size} bytes  ", "dim")] + xrefs_parts(code, code.refs.get(v.addr, [])), w - 1)
        elif kind == "label":
            put(cv, x + 1, y, [(f"loc_{v:x}:  ", "text")] + xrefs_parts(code, code.refs.get(v, [])), w - 1)
        elif kind == "insn":
            here = v == lst.at
            if here:
                cv.tone("cursor", x, y, w, 1)
            cv.put(x + 1, y, f"{code.insns[v].addr:08x}", "accent" if here else "dim")
            put(cv, x + 11, y, insn_parts(code, v, nbytes), w - 11)


def hexview(cv, code, at, x, y, w, rows):
    i = code.insns[at]
    fo = code.elf.file_offset(i.addr)
    put(cv, x, y, [("─" * 2 + " hex ", "dim"), ("─" * max(0, w - 7), "dim")], w)
    if fo is None:
        return
    per = 16 if w >= 76 else 8
    start = (fo // per) * per - (per if rows > 3 else 0)
    data = code.elf.data
    for r in range(rows - 1):
        off = start + r * per
        if off < 0 or off >= len(data):
            continue
        chunk = data[off:off + per]
        cv.put(x + 1, y + 1 + r, f"{off:07x}", "dim")
        cx = x + 10
        for j, b in enumerate(chunk):
            mine = fo <= off + j < fo + i.size
            cv.put(cx + j * 3 + (1 if j >= 8 else 0), y + 1 + r, f"{b:02x}", "accent" if mine else "text")
        ax = cx + per * 3 + 2
        if ax + per <= x + w:
            cv.put(ax, y + 1 + r, "".join(chr(b) if 0x20 <= b < 0x7F else "." for b in chunk), "dim")


def left_pane(cv, lst, rows):
    code = lst.code
    if lst.xrefs is not None:
        put(cv, 1, 1, [("xrefs ", "dim"), (code.where(lst.callers()[0]), "white")], LEFT - 2)
        lst.xi = min(lst.xi, len(lst.xrefs) - 1)
        first = max(0, lst.xi - (rows - 2) + 1)
        for n, a in enumerate(lst.xrefs[first:first + rows - 1]):
            y = 2 + n
            if first + n == lst.xi:
                cv.tone("cursor", 0, y, LEFT - 1, 1)
            put(cv, 1, y, [(f"{code.where(a):<20}", "white"), (f"{a:>7x}", "dim")], LEFT - 2)
        return
    cv.put(1, 1, f"{'function':<17}{'addr':>6}{'size':>6}", "dim")
    here = lst.func()
    k = code.funcs.index(here) if here in code.funcs else 0
    shown = rows - 1
    if k < lst.ftop or k >= lst.ftop + shown:
        lst.ftop = max(0, k - shown // 3)
    for n, f in enumerate(code.funcs[lst.ftop:lst.ftop + shown]):
        y = 2 + n
        if f is here:
            cv.tone("cursor", 0, y, LEFT - 1, 1)
        name = f.name if len(f.name) <= 16 else f.name[:15] + "…"
        cv.put(1, y, f"{name:<17}", "white")
        cv.put(18, y, f"{f.addr:>5x}", "accent" if f is here else "dim")
        cv.put(23, y, f"{f.size:>6}", "dim")


def size(n):
    return f"{n}" if n < 10240 else f"{n / 1024:.1f}K"


def right_pane(cv, code, x, rows):
    lines = [[("syscalls  ", "dim"), (f"{len(code.found.sites)} sites  {len(code.calls)} tags", "text")]]
    for g in code.found.gates:
        lines.append([("mk_call   ", "white"), (f"{g:x}", "dim")])
    lines.append([(f"{'tag':<6}{'call':<{RIGHT - 2 - 6 - 3}}cap", "dim")])
    for c in code.calls:
        cap = "-" if not c.right else f"{c.right.lower()} EPERM" if code.refused(c) else c.right.lower()
        room = max(8, RIGHT - 2 - 6 - len(cap) - 1)
        call = c.call if len(c.call) <= room else c.call[:room - 1] + "…"
        lines.append([(f"{c.name:<6}", "accent"), (f"{call:<{room}} ", "text"), (cap, "amber" if code.refused(c) else "dim")])
    unknown = code.found.unknown
    lines.append([(f"unknown {len(unknown)}", "text")] + ([("  not complete", "text")] if unknown else []))
    for s in unknown:
        lines.append([(f"?     {s.addr:x}  ", "dim"), (s.why, "dim")])
    lines.append([])
    man = code.manifest
    lines.append([("manifest", "dim")])
    if man is None:
        lines.append([("-", "text")])
    else:
        lines.append([("caps      ", "dim"), (f"{man.required:013x}", "text")])
        lines.append([("optional  ", "dim"), (f"{man.optional:013x}" if man.optional else "-", "text")])
        words = " ".join(n.lower() for n in code.abi.bits if man.required & code.abi.bits[n])
        while words:
            cut = words[:RIGHT - 2].rfind(" ") if len(words) > RIGHT - 2 else len(words)
            cut = cut if cut > 0 else RIGHT - 2
            lines.append([(words[:cut], "text")])
            words = words[cut:].lstrip()
    lines.append([])
    lines.append([("segments", "dim")])
    for p in code.elf.segments:
        if p.kind == 1:
            lines.append([(f"{p.mode}  ", "text"), (f"{p.vaddr:>6x}", "dim"), (f"{size(p.memsz):>9}", "text")])
    for n, parts in enumerate(lines[:rows]):
        put(cv, x + 1, 1 + n, parts, RIGHT - 2)
