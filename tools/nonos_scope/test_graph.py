# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The graph of the clock reader of input_router, made as bytes by
test_listing: its blocks, edges and layers, the lines and arrowheads drawn
for them, and a function with a loop and a block that jumps to its own
start. Read by the pinned llvm-objdump."""

import codecs
import fcntl
import json
import os
import pty
import random
import select
import struct
import sys
import tempfile
import termios
import time
import unittest

from nonos_scope import cfg, graph
from nonos_scope.test_listing import ROOT, Made, built_dir, drawn, objdump, opened, text

# At 0x9ea0, in place of what the clock reader calls: a count down with a jump
# back, then a pause that jumps to itself, then a ret nothing reaches.
LOOP = bytes.fromhex("b90a000000" "ffc9" "85c9" "7402" "ebf8" "f390" "ebfc" "c3")


def looped():
    code = bytearray(text())
    code[0x9ea0 - 0x9010:0x9ea0 - 0x9010 + len(LOOP)] = LOOP
    return bytes(code)


def graph_of(where, code=None):
    app = opened(Made(code=code), where)
    app.press(" ")
    return app


def links(lay):
    out = []
    for e, chain in lay.chains.items():
        down = chain[::-1] if e in lay.turned else chain
        out += [(a, b) for a, b in zip(down, down[1:]) if a != b]
    return out


@unittest.skipUnless(objdump(), "the pinned llvm-objdump is not installed")
class Blocks(unittest.TestCase):
    def test_the_clock_reader_has_eleven_blocks_and_sixteen_edges(self):
        g = graph_of("sub_9dd0").graph
        self.assertEqual(([hex(b.addr) for b in g.blocks], len(g.edges)),
                         (["0x9dd0", "0x9de4", "0x9dee", "0x9dfe", "0x9e0d", "0x9e20", "0x9e54", "0x9e61", "0x9e63",
                           "0x9e6e", "0x9e8c"], 16))
        self.assertEqual(sum(b.count for b in g.blocks), 50)
        self.assertEqual(sum(e.taken for e in g.edges), 8, "eight jumps, each with its edge; eight falls")
        self.assertEqual(g.calls(), ["sub_9ea0", "mk_clock_page", "mk_time_monotonic"])
        self.assertEqual(g.data(), [(0xF660, ".bss")])

    def test_layers_put_each_block_below_what_leads_to_it(self):
        for where, code in (("sub_9dd0", None), ("sub_9ea0", looped())):
            g = graph_of(where, code).graph
            lay = g.layout
            for e in g.edges:
                if e.src == e.dst:
                    continue
                up, low = (e.dst, e.src) if e in lay.turned else (e.src, e.dst)
                self.assertGreater(lay.rank[low], lay.rank[up], (where, e))
                self.assertEqual(len(lay.chains[e]), lay.rank[low] - lay.rank[up] + 1, (where, e))
            for layer in lay.layers:
                spans = sorted((lay.x[v], lay.x[v] + lay.width[v]) for v in layer)
                for (a0, a1), (b0, b1) in zip(spans, spans[1:]):
                    self.assertLessEqual(a1, b0, (where, "nothing in a layer overlaps"))

    def test_a_loop_is_turned_and_a_jump_to_its_own_start_is_drawn_beside_it(self):
        g = graph_of("sub_9ea0", looped()).graph
        self.assertEqual([hex(b.addr) for b in g.blocks], ["0x9ea0", "0x9ea5", "0x9eab", "0x9ead", "0x9eb1"])
        self.assertEqual(sorted((e.src, e.dst, e.taken) for e in g.edges),
                         [(0, 1, False), (1, 2, False), (1, 3, True), (2, 1, True), (3, 3, True)])
        self.assertEqual({(e.src, e.dst) for e in g.layout.turned}, {(2, 1), (3, 3)})
        chars = [c for c, _ in g.cells.values()]
        self.assertEqual(chars.count("▲"), 1)
        self.assertEqual(chars.count("◄"), 1)
        x, y = g.boxes[1]
        self.assertIn(("▲", "accent"), [g.cells.get((xx, y + cfg.BOX_H)) for xx in range(x, x + graph.BOX_W)])

    def test_the_sweeps_find_fewer_crossings_than_a_worse_order(self):
        g = graph_of("sub_9dd0").graph
        lay, ls = g.layout, links(g.layout)
        self.assertEqual(lay.crossings, cfg.count_crossings(lay.layers, ls))
        worse = [list(reversed(l)) if k % 2 else l for k, l in enumerate(lay.layers)]
        self.assertGreater(cfg.count_crossings(worse, ls), lay.crossings)
        best, least = cfg.order(worse, ls)
        self.assertLess(least, cfg.count_crossings(worse, ls))
        self.assertEqual(least, cfg.count_crossings(best, ls))

    def test_runs_in_one_lane_never_touch(self):
        rnd = random.Random(7)
        for _ in range(200):
            runs = [(n, a, a + rnd.randint(1, 30)) for n, a in enumerate(rnd.randint(0, 60) for _ in range(rnd.randint(1, 9)))]
            lane = cfg.lanes(runs)
            for i, a0, a1 in runs:
                for j, b0, b1 in runs:
                    if i < j and lane[i] == lane[j]:
                        self.assertTrue(a1 < b0 - 1 or b1 < a0 - 1, (runs, lane))


@unittest.skipUnless(objdump(), "the pinned llvm-objdump is not installed")
class Picture(unittest.TestCase):
    def test_every_edge_ends_in_an_arrowhead_at_its_block_and_no_line_crosses_a_box(self):
        for where, code in (("sub_9dd0", None), ("sub_9ea0", looped())):
            g = graph_of(where, code).graph
            heads = {}
            for (x, y), (c, role) in g.cells.items():
                if c in "▼▲":
                    heads[(x, y)] = (c, role)
                for n, (bx, by) in g.boxes.items():
                    self.assertFalse(bx <= x < bx + graph.BOX_W and by <= y < by + cfg.BOX_H, (where, x, y, c))
            edges = [e for e in g.edges if e.src != e.dst]
            self.assertEqual(len(heads), len(edges), where)
            for e in edges:
                x, y = g.boxes[e.dst]
                side = y - 1 if e not in g.layout.turned else y + cfg.BOX_H
                at = [heads.get((xx, side)) for xx in range(x, x + graph.BOX_W)]
                want = ("▼" if e not in g.layout.turned else "▲", "accent" if e.taken else "dim")
                self.assertIn(want, at, (where, e))

    def test_every_size_draws_the_head_the_boxes_in_view_and_the_bars(self):
        for w, h in ((80, 24), (100, 30), (150, 46), (200, 60)):
            app = graph_of("sub_9dd0")
            app.graph.sel = 10
            cv = drawn(app, w, h)
            self.assertEqual(cv.faults, [], (w, h))
            lines = cv.lines()
            self.assertTrue(lines[0].startswith(" graph  input_router  sub_9dd0"))
            self.assertIn("sub_9dd0  194 bytes  50 insns  11 blocks  16 edges  xrefs 1", lines[1])
            self.assertIn("calls  sub_9ea0  mk_clock_page  mk_time_monotonic", lines[2])
            self.assertIn("data   f660 .bss", lines[3])
            y = next(y for y, l in enumerate(lines) if "│ loc_9e8c" in l)
            x = lines[y].index("│ loc_9e8c") + 2
            self.assertEqual(cv.cells[y][x][1], "accent", "the block under the cursor")
            self.assertIn("cursor", cv.toned(x, y))
            self.assertIn("loc_9e8c  .text+0xe7c  11/11", lines[-1])
        full = drawn(graph_of("sub_9dd0"), 200, 60).lines()
        for b in ("9dd0", "9de4", "9dee", "9dfe", "9e0d", "9e20", "9e54", "9e61", "9e63", "9e6e", "9e8c"):
            self.assertEqual(sum(l.count(f"│ loc_{b} ") for l in full), 1, b)


@unittest.skipUnless(objdump(), "the pinned llvm-objdump is not installed")
class Keys(unittest.TestCase):
    def test_space_opens_on_the_cursor_block_arrows_move_and_enter_and_esc_go_back(self):
        app = opened(Made(), "sub_9dd0+0x58")
        app.press(" ")
        g = app.graph
        self.assertEqual((app.screen, g.blocks[g.sel].addr), ("graph", 0x9e20))
        app.press("down")
        self.assertEqual(g.layout.rank[g.sel], g.layout.rank[5] + 1)
        app.press("up")
        self.assertEqual(g.sel, 5)
        app.press("left")
        self.assertLess(g.boxes[g.sel][0], g.boxes[5][0])
        app.press("tab")
        app.press("enter")
        self.assertEqual(app.screen, "listing")
        self.assertEqual(app.listing.code.insns[app.listing.at].addr, g.blocks[g.sel].addr)
        app.press("esc")
        self.assertEqual(app.listing.code.insns[app.listing.at].addr, 0x9e28, "Enter in the graph is a step Esc takes back")
        app.press(" ")
        app.press("esc")
        self.assertEqual(app.screen, "listing")


@unittest.skipUnless(objdump(), "the pinned llvm-objdump is not installed")
class Output(unittest.TestCase):
    def test_json_text_and_dump(self):
        from nonos_scope.test_listing import Output as Listing
        run = Listing.run_main
        status, out = run(self, "graph", "input_router", "sub_9dd0", "--json")
        f = json.loads(out)
        self.assertEqual((status, f["insns"], len(f["blocks"]), len(f["edges"])), (0, 50, 11, 16))
        self.assertEqual(f["calls"], ["sub_9ea0", "mk_clock_page", "mk_time_monotonic"])
        status, out = run(self, "graph", "input_router", "sub_9dd0")
        self.assertIn("loc_9dd0  layer 0  6 insns  -> loc_9e20 taken, loc_9de4", out)
        status, out = run(self, "graph", "input_router", "sub_9dd0", "--dump", "100x30")
        self.assertTrue(out.splitlines()[0].startswith(" graph  input_router  sub_9dd0"))
        self.assertEqual(run(self, "graph")[0], 64)


@unittest.skipUnless(objdump(), "the pinned llvm-objdump is not installed")
class Walk(unittest.TestCase):
    def test_caps_enter_space_esc_on_a_pseudo_terminal(self):
        try:
            for one in os.openpty():
                os.close(one)
        except OSError:
            self.skipTest("no pseudo-terminal in this sandbox")
        target = built_dir()
        pid, fd = pty.fork()
        if pid == 0:
            os.environ.update({"TERM": "xterm-256color", "LANG": "C.UTF-8", "NONOS_CONFIG_DIR": tempfile.mkdtemp(),
                               "CARGO_TARGET_DIR": str(target)})
            os.chdir(ROOT / "tools")
            os.execv(sys.executable, [sys.executable, "-B", "-m", "nonos_scope", "listing", "input_router", "sub_9dd0"])
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
        text_, seen = codecs.getincrementaldecoder("utf-8")("replace"), [""]

        def until(word):
            limit = time.time() + 20
            while word not in seen[0] and time.time() < limit:
                if select.select([fd], [], [], 0.2)[0]:
                    try:
                        seen[0] += text_.decode(os.read(fd, 65536))
                    except OSError:
                        break
            found = word in seen[0]
            seen[0] = ""
            return found

        try:
            self.assertTrue(until("listing"))
            os.write(fd, b" ")
            self.assertTrue(until("11 blocks"))
            os.write(fd, b"\x1b")
            self.assertTrue(until(" listing "))
            time.sleep(0.3)                 # an Esc and a key close behind it read as one Alt key
            os.write(fd, b":q!\r")
            status, limit = None, time.time() + 20
            while status is None and time.time() < limit:
                done, raw = os.waitpid(pid, os.WNOHANG)
                status = os.waitstatus_to_exitcode(raw) if done else None
                if status is None and select.select([fd], [], [], 0.1)[0]:
                    try:
                        os.read(fd, 65536)      # keep reading, so the last screen it writes never blocks it
                    except OSError:
                        pass
            self.assertEqual(status, 0)
        finally:
            try:
                os.kill(pid, 9)
            except OSError:
                pass
            os.close(fd)


if __name__ == "__main__":
    unittest.main()
