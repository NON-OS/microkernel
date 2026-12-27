# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The graph of one function: its blocks (split where a jump lands and after
each jump or return), the edges between them, and a layout in layers from
top to bottom.

The layout is the layered one: edges that close a loop are turned for the
layering (found by a walk from the entry), each block goes one layer below
the lowest block that leads to it, an edge longer than one layer passes
through a point of its own in each layer between, the order inside each
layer is swept up and down by the mean place of the neighbours and the
order with the fewest crossings is kept, and each edge between two layers
gets a lane of its own where its level run would touch another."""

from dataclasses import dataclass, field

from .code import JUMPS

STOPS = ("ud2", "hlt", "int3")
BOX_H = 4                   # top line, head, last instruction, bottom line
SWEEPS = 12


@dataclass
class Block:
    addr: int
    first: int              # instruction indexes, first and one past last
    last: int

    @property
    def count(self):
        return self.last - self.first


@dataclass(frozen=True)
class Edge:
    src: int                # block numbers
    dst: int
    taken: bool             # a jump taken, rather than the fall to the next block


def blocks(code, func):
    """([Block], [Edge]) of a function."""
    body = code.insns[func.first:func.last]
    inside = {i.addr for i in body}
    leaders = {func.addr}
    for k, i in enumerate(body):
        if i.mnemonic in JUMPS and i.target in inside:
            leaders.add(i.target)
        if (i.mnemonic in JUMPS or i.mnemonic.startswith("ret") or i.mnemonic in STOPS) and k + 1 < len(body):
            leaders.add(body[k + 1].addr)
    out = []
    for k, i in enumerate(body):
        if i.addr in leaders:
            out.append(Block(i.addr, func.first + k, func.first + k + 1))
        else:
            out[-1].last = func.first + k + 1
    number = {b.addr: n for n, b in enumerate(out)}
    edges = []
    for n, b in enumerate(out):
        end = code.insns[b.last - 1]
        if end.mnemonic in JUMPS and end.target in number:
            edges.append(Edge(n, number[end.target], True))
        falls = not (end.mnemonic == "jmp" or end.mnemonic.startswith("ret") or end.mnemonic in STOPS)
        if falls and n + 1 < len(out):
            edges.append(Edge(n, n + 1, False))
    return out, edges


# the layout

@dataclass
class Layout:
    layers: list = field(default_factory=list)      # [[node]]; a node is a block number or ("p", edge, k)
    rank: dict = field(default_factory=dict)        # node: layer
    x: dict = field(default_factory=dict)           # node: left cell
    width: dict = field(default_factory=dict)       # node: cells
    turned: set = field(default_factory=set)        # the edges that close a loop
    chains: dict = field(default_factory=dict)      # edge: [node from its start to its end, in layout order]
    crossings: int = 0


def loops(n, edges):
    """The edges that go back to a block still on the walk from the entry."""
    out, state = set(), [0] * n
    succ = {}
    for e in edges:
        succ.setdefault(e.src, []).append(e)
    for root in range(n):
        if state[root]:
            continue
        stack = [(root, iter(succ.get(root, [])))]
        state[root] = 1
        while stack:
            node, it = stack[-1]
            e = next(it, None)
            if e is None:
                state[node] = 2
                stack.pop()
            elif state[e.dst] == 1:
                out.add(e)
            elif state[e.dst] == 0:
                state[e.dst] = 1
                stack.append((e.dst, iter(succ.get(e.dst, []))))
    return out


def ranks(n, edges, turned):
    """{block: layer}: one below the lowest block leading to it, with the loop edges turned."""
    down = [(e.dst, e.src) if e in turned else (e.src, e.dst) for e in edges if e.src != e.dst]
    rank = {b: 0 for b in range(n)}
    for _ in range(n):
        moved = False
        for a, b in down:
            if rank[b] < rank[a] + 1:
                rank[b] = rank[a] + 1
                moved = True
        if not moved:
            break
    return rank


def count_crossings(layers, links):
    total = 0
    for k in range(len(layers) - 1):
        pos_a = {v: i for i, v in enumerate(layers[k])}
        pos_b = {v: i for i, v in enumerate(layers[k + 1])}
        pairs = [(pos_a[a], pos_b[b]) for a, b in links if a in pos_a and b in pos_b]
        for i in range(len(pairs)):
            for j in range(i + 1, len(pairs)):
                if (pairs[i][0] - pairs[j][0]) * (pairs[i][1] - pairs[j][1]) < 0:
                    total += 1
    return total


def order(layers, links):
    """The order of each layer with the fewest crossings, by sweeps of the mean place."""
    up, down = {}, {}
    for a, b in links:
        down.setdefault(a, []).append(b)
        up.setdefault(b, []).append(a)
    best, least = [list(l) for l in layers], count_crossings(layers, links)
    now = [list(l) for l in layers]
    for sweep in range(SWEEPS):
        going_down = sweep % 2 == 0
        seq = range(1, len(now)) if going_down else range(len(now) - 2, -1, -1)
        for k in seq:
            other = now[k - 1] if going_down else now[k + 1]
            pos = {v: i for i, v in enumerate(other)}
            near = up if going_down else down
            keys = {}
            for i, v in enumerate(now[k]):
                ps = [pos[u] for u in near.get(v, []) if u in pos]
                keys[v] = sum(ps) / len(ps) if ps else i
            now[k].sort(key=keys.get)
        c = count_crossings(now, links)
        if c < least:
            best, least = [list(l) for l in now], c
    return best, least


def layout(code, blks, edges, box_w):
    """The Layout of a function's blocks."""
    out = Layout()
    out.turned = loops(len(blks), edges)
    rank = ranks(len(blks), edges, out.turned)
    out.rank = dict(rank)
    links = []
    for e in edges:
        a, b = (e.dst, e.src) if e in out.turned else (e.src, e.dst)
        if a == b:
            out.chains[e] = [e.src, e.dst]
            continue
        chain = [a]
        for k in range(rank[a] + 1, rank[b]):
            p = ("p", e, k)
            out.rank[p] = k
            chain.append(p)
        chain.append(b)
        links += list(zip(chain, chain[1:]))
        out.chains[e] = chain if e not in out.turned else chain[::-1]
    depth = max(out.rank.values(), default=0) + 1
    layers = [[] for _ in range(depth)]
    for v in sorted(out.rank, key=lambda v: (v if isinstance(v, int) else len(blks) + v[2] * 1000 + edges.index(v[1]))):
        layers[out.rank[v]].append(v)
    out.layers, out.crossings = order(layers, links)
    for v in out.rank:
        out.width[v] = box_w if isinstance(v, int) else 1
    place(out, links)
    return out


def place(out, links, gap=3):
    """Left cells: packed in order, then pulled toward the mean of the neighbours, keeping the order."""
    nbr = {}
    for a, b in links:
        nbr.setdefault(a, []).append(b)
        nbr.setdefault(b, []).append(a)
    for layer in out.layers:
        x = 0
        for v in layer:
            out.x[v] = x
            x += out.width[v] + gap
    centre = lambda v: out.x[v] + out.width[v] / 2
    for _ in range(8):
        for layer in out.layers:
            want = []
            for v in layer:
                ns = nbr.get(v, [])
                want.append(sum(centre(u) for u in ns) / len(ns) - out.width[v] / 2 if ns else out.x[v])
            x = None
            for v, w in zip(layer, want):
                w = int(round(w))
                out.x[v] = w if x is None else max(w, x)
                x = out.x[v] + out.width[v] + gap
    least = min(out.x.values(), default=0)
    for v in out.x:
        out.x[v] -= least


def lanes(runs):
    """{run id: lane} so that no two level runs in one lane touch."""
    out, ends = {}, []
    for rid, lo, hi in sorted(runs, key=lambda r: (r[1], r[2])):
        for k, end in enumerate(ends):
            if end < lo - 1:
                ends[k] = hi
                out[rid] = k
                break
        else:
            out[rid] = len(ends)
            ends.append(hi)
    return out
