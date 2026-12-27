# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Screen 3, graph: the blocks of one function in layers from top to bottom
(cfg.py), each a box with its loc_ name and its count of instructions, joined
by lines with an arrowhead at the block they lead to; a jump taken in the
accent, the fall to the next block grey. Above it the function: its size,
counts, what it calls and the data it reads or writes. It scrolls when it
does not fit."""

from . import bars, cfg

BOX_W = 22
U, D, L, R = 1, 2, 4, 8
LINES = {U | D: "│", L | R: "─", D | R: "┌", D | L: "┐", U | R: "└", U | L: "┘", U | D | R: "├", U | D | L: "┤",
         L | R | D: "┬", L | R | U: "┴", U | D | L | R: "┼", U: "│", D: "│", L: "─", R: "─"}
HEAD = 4                    # rows above the drawing: three of facts, one rule


class Graph:
    """The graph of the function under the listing's cursor."""

    def __init__(self, listing, func):
        self.listing, self.func = listing, func
        code = listing.code
        self.blocks, self.edges = cfg.blocks(code, func)
        self.layout = cfg.layout(code, self.blocks, self.edges, BOX_W)
        here = next((n for n, b in enumerate(self.blocks) if b.first <= listing.at < b.last), 0)
        self.sel = here
        self.ox = self.oy = 0
        self.cells, self.boxes, self.size = picture(code, self)

    # facts

    def calls(self):
        """The names a function calls, in order: a kernel call by the name libc gives it."""
        code, out = self.listing.code, []
        for i in code.insns[self.func.first:self.func.last]:
            if i.mnemonic != "call" or i.target is None:
                continue
            site = code.sites.get(i.addr)
            if site is not None:
                name = code.call_of(site.tag).call if site.tag is not None else "mk_call ?"
            else:
                name = code.target_name(i.target)
            if name not in out:
                out.append(name)
        return out

    def data(self):
        code, out = self.listing.code, []
        for i in code.insns[self.func.first:self.func.last]:
            _, addr = code.data(i)
            if addr is not None and addr not in [a for a, _ in out]:
                out.append((addr, code.section_of(addr)[0]))
        return out

    # keys

    def press(self, key, app):
        centre = {n: (x + BOX_W // 2, y) for n, (x, y) in self.boxes.items()}
        moves = {"up": (0, -1), "k": (0, -1), "down": (0, 1), "j": (0, 1), "left": (-1, 0), "h": (-1, 0),
                 "right": (1, 0), "l": (1, 0)}
        if key in moves:
            dx, dy = moves[key]
            cx, cy = centre[self.sel]
            ahead = [(abs(x - cx) + abs(y - cy) * 3, n) for n, (x, y) in centre.items()
                     if n != self.sel and ((x - cx) * dx > 0 if dx else (y - cy) * dy > 0)]
            if ahead:
                self.sel = min(ahead)[1]
        elif key == "tab":
            self.sel = (self.sel + 1) % len(self.blocks)
        elif key == "enter":
            self.listing.go(self.blocks[self.sel].first)
            app.screen = "listing"
        elif key in ("esc", " "):
            app.screen = "listing"
        else:
            return False
        return True


def ports(n, x, w):
    """The cells along a box's side where n lines meet it."""
    return [x + 1 + (k + 1) * (w - 2) // (n + 1) for k in range(n)]


def picture(code, g):
    """({(x, y): (char, role)}, {block: (x, y)}, (width, height)) of the whole graph."""
    lay, blocks = g.layout, g.blocks
    segs = []                                       # (upper node, lower node, edge, last of its chain)
    for e, chain in lay.chains.items():
        down = chain[::-1] if e in lay.turned else chain
        for k in range(len(down) - 1):
            if down[k] != down[k + 1]:
                segs.append((down[k], down[k + 1], e, k == len(down) - 2))
    # ports: lines leave a node at the bottom and reach the next at the top, sorted by the far end
    out_of, into = {}, {}
    for s in segs:
        out_of.setdefault(s[0], []).append(s)
        into.setdefault(s[1], []).append(s)
    px = lambda v: lay.x[v]
    port_at = {}
    for v, ss in out_of.items():
        ss.sort(key=lambda s: px(s[1]))
        xs = ports(len(ss), px(v), lay.width[v]) if isinstance(v, int) else [px(v)] * len(ss)
        for s, x in zip(ss, xs):
            port_at[("out", s)] = x
    for v, ss in into.items():
        ss.sort(key=lambda s: px(s[0]))
        xs = ports(len(ss), px(v), lay.width[v]) if isinstance(v, int) else [px(v)] * len(ss)
        for s, x in zip(ss, xs):
            port_at[("in", s)] = x
    # rows: each layer's boxes, then a gap with a lane for each level run that would touch another
    tops, y = [], 0
    gaps = []
    for k, layer in enumerate(lay.layers):
        tops.append(y)
        y += cfg.BOX_H
        runs = [(n, min(port_at[("out", s)], port_at[("in", s)]), max(port_at[("out", s)], port_at[("in", s)]))
                for n, s in enumerate(segs) if lay.rank[s[0]] == k and port_at[("out", s)] != port_at[("in", s)]]
        lane = cfg.lanes(runs)
        gaps.append(lane)
        y += 2 + (max(lane.values()) + 1 if lane else 0)
    cells = {}

    def mark(x, y, bits, role):
        old_bits, old_role = cells.get((x, y), (0, None))
        if isinstance(old_bits, str):
            return
        cells[(x, y)] = (old_bits | bits, role if old_role != "accent" else old_role)

    def run_v(x, y1, y2, role):
        lo, hi = min(y1, y2), max(y1, y2)
        for yy in range(lo, hi + 1):
            mark(x, yy, (U if yy > lo else 0) | (D if yy < hi else 0) or U | D, role)

    def run_h(y, x1, x2, role):
        lo, hi = min(x1, x2), max(x1, x2)
        for xx in range(lo, hi + 1):
            mark(xx, y, (L if xx > lo else 0) | (R if xx < hi else 0), role)

    order = sorted(range(len(segs)), key=lambda n: segs[n][2].taken)     # taken last, so the accent wins
    for n in order:
        a, b, e, last = segs[n]
        role = "accent" if e.taken else "dim"
        k = lay.rank[a]
        x1, x2 = port_at[("out", segs[n])], port_at[("in", segs[n])]
        bottom = tops[k] + cfg.BOX_H
        y1 = bottom if isinstance(a, int) else tops[k]          # a point carries the line through its layer
        y2 = tops[k + 1] - 1
        lane = gaps[k].get(n)
        if lane is None:
            run_v(x1, y1, y2, role)
        else:
            ly = bottom + 1 + lane
            run_v(x1, y1, ly, role)
            run_h(ly, x1, x2, role)
            run_v(x2, ly, y2, role)
        if e in lay.turned and k == lay.rank[a] and a == lay.chains[e][-1]:
            cells[(x1, y1)] = ("▲", role)                       # a loop: the line climbs into the block it leads to
        elif last and isinstance(b, int):
            cells[(x2, y2)] = ("▼", role)
    boxes = {}
    for v, x in lay.x.items():
        if not isinstance(v, int):
            continue
        y = tops[lay.rank[v]]
        boxes[v] = (x, y)
    for e in g.edges:
        if e.src == e.dst:                                  # a block that jumps to its own start
            x, yy = boxes[e.src]
            role = "accent" if e.taken else "dim"
            for dx, dy, c in ((BOX_W, 1, "─"), (BOX_W + 1, 1, "┐"), (BOX_W + 1, 2, "┘"), (BOX_W, 2, "◄")):
                cells[(x + dx, yy + dy)] = (c, role)
    width = max([x + lay.width[v] + 2 for v, x in lay.x.items()] + [1])
    height = y
    for (x, yy), (c, _) in list(cells.items()):
        if not isinstance(c, str):
            cells[(x, yy)] = (LINES.get(c, "│"), cells[(x, yy)][1])
    return cells, boxes, (width, height)


def box_text(code, blk):
    """The second line of a box: its kernel call if it makes one, else its last instruction."""
    for k in range(blk.first, blk.last):
        site = code.sites.get(code.insns[k].addr)
        if site is not None and site.tag is not None:
            c = code.call_of(site.tag)
            return [(c.name, "accent"), (" " + c.call, "text")]
    i = code.insns[blk.last - 1]
    word = code.target_name(i.target) if i.target is not None else code.data(i)[0]
    loud = i.mnemonic in ("call", "syscall") or i.mnemonic.startswith("ret")
    return [(i.mnemonic + " ", "white" if loud else "text"), (word, "text")]


def draw(cv, app):
    g = app.graph
    code = g.listing.code
    f = g.func
    tree = app.tree
    bars.top(cv, f"graph  {g.listing.program.name}  {f.name}", [tree.version, app.name + ("*" if app.unsaved else ""), tree.arch])
    from .listing import put
    refs = code.refs.get(f.addr, [])
    put(cv, 1, 1, [(f.name, "white"), (f"  {f.size} bytes  {f.last - f.first} insns  {len(g.blocks)} blocks  "
                                         f"{len(g.edges)} edges  xrefs {len(refs)}", "dim")], cv.w - 2)
    calls = g.calls()
    put(cv, 1, 2, [("calls  ", "dim"), ("  ".join(calls) if calls else "-", "white")], cv.w - 2)
    data = g.data()
    put(cv, 1, 3, [("data   ", "dim"), ("  ".join(f"{a:x} {s}" for a, s in data) if data else "-", "text")], cv.w - 2)
    cv.put(0, HEAD, "─" * cv.w, "dim")
    view_w, view_h = cv.w - 2, cv.h - 2 - HEAD - 1
    width, height = g.size
    bx, by = g.boxes[g.sel]
    if bx < g.ox or bx + BOX_W > g.ox + view_w:
        g.ox = max(0, bx + BOX_W // 2 - view_w // 2)
    if by < g.oy or by + cfg.BOX_H > g.oy + view_h:
        g.oy = max(0, by - view_h // 3)
    left = 1 + max(0, (view_w - width) // 2) - g.ox
    top = HEAD + 1 - g.oy
    inside = lambda x, y: 1 <= x < cv.w - 1 and HEAD + 1 <= y < cv.h - 1
    for (x, y), (c, role) in g.cells.items():
        if inside(left + x, top + y):
            cv.put(left + x, top + y, c, role)
    for n, (x, y) in g.boxes.items():
        blk = g.blocks[n]
        here = n == g.sel
        rows = ["┌" + "─" * (BOX_W - 2) + "┐", None, None, "└" + "─" * (BOX_W - 2) + "┘"]
        for k, row in enumerate(rows):
            yy = top + y + k
            if not HEAD < yy < cv.h - 1:
                continue
            if here:
                for xx in range(left + x, left + x + BOX_W):
                    if inside(xx, yy):
                        cv.tone("cursor", xx, yy, 1, 1)
            if row is not None:
                for j, ch in enumerate(row):
                    if inside(left + x + j, yy):
                        cv.put(left + x + j, yy, ch, "accent" if here else "dim")
                continue
            if k == 1:
                name, count = f"loc_{blk.addr:x}", f"{blk.count}"
                parts = [(name, "accent" if here else "white"), (" " * (BOX_W - 4 - len(name) - len(count)), "text"), (count, "dim")]
            else:
                parts = box_text(code, blk)
            for xx, ch in ((left + x, "│"), (left + x + BOX_W - 1, "│")):
                if inside(xx, yy):
                    cv.put(xx, yy, ch, "accent" if here else "dim")
            x0 = left + x + 2
            room = max(0, min(BOX_W - 4, cv.w - 1 - x0))
            if x0 >= 1 and room:
                put(cv, x0, yy, parts, room)
    blk = g.blocks[g.sel]
    name, off = code.section_of(blk.addr)
    bars.bottom(cv, app, f"loc_{blk.addr:x}  {name}+{off:#x}  {g.sel + 1}/{len(g.blocks)}  {g.layout.crossings} crossings")
