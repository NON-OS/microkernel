# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The caps screen drawn into cells at each size and read back against the
catalogue of this tree; its keys; its colours with 24 bits, 256, 16 and
none; its text and JSON; and a walk on a pseudo-terminal."""

import codecs
import fcntl
import io
import json
import os
import pty
import re
import select
import struct
import sys
import tempfile
import termios
import time
import unittest
from contextlib import redirect_stdout
from pathlib import Path

from nonos_menu.canvas import Canvas

from nonos_scope import __main__ as cli
from nonos_scope import caps, look, model, screens
from nonos_scope.app import Scope

TREE = model.Tree()
SIZES = ((80, 24), (100, 30), (150, 46), (200, 60))
TOOLS = Path(__file__).resolve().parents[1]


def drawn(app, w, h):
    app.size = (w, h)
    cv = Canvas(w, h)
    screens.draw(cv, app)
    return cv.flat()


def scope():
    a = Scope(TREE)
    a.path = os.path.join(tempfile.mkdtemp(), "config")
    return a


class Grid(unittest.TestCase):
    def test_every_row_is_the_catalogue_at_every_size(self):
        a = scope()
        for w, h in SIZES:
            for row, col in ((0, 0), (len(TREE.programs) - 1, len(a.columns) - 1), (40, 20)):
                a.row, a.col = row, col
                cv = drawn(a, w, h)
                self.assertEqual(cv.faults, [], (w, h, row, col))
                lines = [line.ljust(w) for line in cv.lines()]
                hx, cx, shown, pane, header = caps.geometry(w, h, a.columns)
                rows = a.rows()
                body = h - 2 - header
                self.assertLessEqual(a.top, a.row)
                self.assertLess(a.row, a.top + body)
                for i in range(min(body, len(rows) - a.top)):
                    p, line = rows[a.top + i], lines[1 + header + i]
                    self.assertEqual(line[2:2 + caps.NAME].rstrip(), p.name[:caps.NAME], (w, i))
                    self.assertEqual(line[hx:hx + caps.HEX], f"{p.required:013x}", (w, p.name))
                    for k, (_, bit) in enumerate(a.columns[a.left:a.left + shown]):
                        want = "x" if p.required & bit else "o" if p.optional & bit else "·"
                        self.assertEqual(line[cx + k * caps.CELL], want, (w, p.name, k))
                for k, (name, _) in enumerate(a.columns[a.left:a.left + shown]):
                    down = "".join(lines[y][cx + k * caps.CELL] for y in range(1, 1 + header)).strip()
                    self.assertEqual(down, name.lower()[:header], (w, name))
                self.assertLessEqual(a.left, a.col)
                self.assertLess(a.col, a.left + shown)

    def test_the_cursor_row_and_the_chosen_column_are_lit(self):
        a = scope()
        a.row, a.col = 3, 2
        cv = drawn(a, 150, 46)
        hx, cx, shown, pane, header = caps.geometry(150, 46, a.columns)
        y = 1 + header + 3 - a.top
        self.assertIn("cursor", cv.toned(2, y))
        self.assertEqual(cv.cells[y][hx][1], "accent", "the address of the cursor row")
        self.assertEqual(cv.cells[y + 1][hx][1], "dim")
        x = cx + (a.col - a.left) * caps.CELL
        self.assertEqual(cv.cells[header][x][1], "accent", "the name of the chosen column")
        self.assertIn("bar", cv.toned(0, 0))
        self.assertIn("bar", cv.toned(0, 45))

    def test_the_pane_says_what_the_capsule_mk_says_and_how_many_hold_each_right(self):
        a = scope()
        a.row = next(i for i, p in enumerate(a.rows()) if p.name == "input_router")
        text = "\n".join(drawn(a, 150, 46).lines())
        p = a.current()
        self.assertEqual(p.name, "input_router")
        self.assertIn(("dir      " + p.dir)[:caps.PANE - 3] + "…", text, "a value past the pane is cut with …")
        self.assertIn(f"caps     {p.required:013x}", text)
        for name, bit in TREE.bits.items():
            if p.required & bit:
                holders = sum(1 for q in TREE.programs if (q.required | q.optional) & bit)
                self.assertRegex(text, rf"{bit.bit_length() - 1:>2}  {name.lower()}\s+{holders}\b")
        a.row = next(i for i, q in enumerate(a.rows()) if q.optional)        # a right held optional by some counts them too
        q = a.current()
        text_q = "\n".join(drawn(a, 150, 46).lines())
        for name, bit in TREE.bits.items():
            if q.optional & bit:
                holders = sum(1 for r in TREE.programs if (r.required | r.optional) & bit)
                self.assertRegex(text_q, rf"{bit.bit_length() - 1:>2}  {name.lower()}\s+{holders}\b")
        self.assertIn(f"peers {len(p.peers)}", text)
        self.assertIn(f"held by none {len(TREE.none())}", text)
        self.assertIn("built    " + (str(TREE.built(p).relative_to(TREE.root)) if TREE.built(p) else "not built  make image"), text)
        self.assertEqual(caps.shown(Path("/elsewhere/input_router"), TREE.root), "/elsewhere/input_router")
        self.assertEqual(caps.shown(TREE.root / "target" / "x", TREE.root), "target/x")

    def test_the_bars_name_what_is_open_and_where(self):
        a = scope()
        lines = drawn(a, 150, 46).lines()
        self.assertTrue(lines[0].startswith(" caps"))
        self.assertTrue(lines[0].endswith(f"{TREE.version}  {a.name}  {TREE.arch}"))
        self.assertTrue(lines[-1].startswith(" :"))
        self.assertTrue(lines[-1].endswith(f"/{len(TREE.programs)}  1/{len(a.columns)}"))

    def test_a_terminal_too_small_says_its_size(self):
        self.assertEqual(drawn(scope(), 79, 24).lines()[0], "79x24 < 80x24")


class Keys(unittest.TestCase):
    def test_moves_sort_and_find(self):
        a = scope()
        for k in ("j", "down", "k"):
            a.press(k)
        self.assertEqual(a.row, 1)
        a.press("l")
        a.press("right")
        self.assertEqual(a.col, 2)
        a.col = [n for n, _ in a.columns].index("DEBUG")      # held x by some, o by many, by none by others
        name = a.current().name
        a.press("c")
        self.assertEqual(a.current().name, name, "the cursor stays on its program")
        bit = a.columns[a.col][1]
        held = ["x" if p.required & bit else "o" if p.optional & bit else "" for p in a.rows()]
        self.assertEqual(held, sorted(held, key=lambda v: {"x": 0, "o": 1, "": 2}[v]))
        self.assertEqual(len(set(held)), 3)
        for k in "/input_rou":
            a.press(k)
        a.press("enter")
        self.assertEqual(a.current().name, "input_router")
        for k in "/zzzz":
            a.press(k)
        a.press("enter")
        self.assertTrue(a.bad and "no zzzz" in a.message)

    def test_space_puts_a_program_in_with_what_it_needs_and_takes_it_out(self):
        a = scope()
        slug = next(s for s in sorted(TREE.cat.metas) if s not in a.choice.on and TREE.cat.wanted(s, a.choice.on))
        a.row = next(i for i, p in enumerate(a.rows()) if p.slug == slug)
        a.press(" ")
        self.assertIn(slug, a.choice.on)
        self.assertLessEqual(set(TREE.cat.wanted(slug, a.saved.on)), a.choice.on)
        self.assertTrue(a.unsaved)
        self.assertEqual(a.mark(a.current()), "●")
        a.press(" ")
        self.assertNotIn(slug, a.choice.on)
        always = next(i for i, p in enumerate(a.rows()) if p.slug in TREE.cat.mandatory)
        a.row = always
        a.press(" ")
        self.assertIn(a.current().slug, a.choice.on)

    def test_d_sets_the_choice_beside_each_goal(self):
        a = scope()
        a.press("d")
        a.press("d")
        self.assertNotIn(a.diff, (None, a.name), "a goal other than the choice")
        goal = TREE.goal(a.diff)
        for p in a.rows():
            want = "+" if p.slug in a.choice.on - goal.on else "-" if p.slug in goal.on - a.choice.on else "●" if p.slug in a.choice.on else " "
            self.assertEqual(a.mark(p), want, p.name)
        a.press("esc")
        self.assertIsNone(a.diff)

    def test_the_prompt_writes_refuses_to_lose_a_change_and_leaves(self):
        a = scope()
        a.row = next(i for i, p in enumerate(a.rows()) if p.slug not in a.choice.on)
        a.press(" ")
        for k in ":q":
            a.press(k)
        a.press("enter")
        self.assertFalse(a.quit)
        self.assertIn("unsaved", a.message)
        for k in ":w":
            a.press(k)
        a.press("enter")
        self.assertTrue(os.path.exists(a.path))
        self.assertFalse(a.unsaved)
        for k in ":q":
            a.press(k)
        a.press("enter")
        self.assertTrue(a.quit)
        b = scope()
        for k in ":goal Server":
            b.press(k)
        b.press("enter")
        self.assertEqual((b.name, b.choice), ("Server", TREE.goal("Server")))
        for k in ":nope":
            b.press(k)
        b.press("enter")
        self.assertIn("no :nope", b.message)


class Colours(unittest.TestCase):
    def test_each_kind_of_terminal_gets_its_codes(self):
        a = scope()
        cv = drawn(a, 100, 30)
        for colours, allowed in ((0, {"0", "1", "4", "7"}), (16, {"0", "1", "4", "7", "33", "36"})):
            codes = set(";".join(re.findall(r"\x1b\[([0-9;]*)m", "".join(look.rows(cv, colours)))).split(";"))
            self.assertLessEqual(codes, allowed | {""}, colours)
        self.assertIn("38;5;", "".join(look.rows(cv, 256)))
        self.assertIn("48;2;32;56;59", "".join(look.rows(cv, 2 ** 24)), "the cursor row ground")
        self.assertIn("38;2;102;255;255", "".join(look.rows(cv, 2 ** 24)), "the accent")
        bare = look.rows(cv, 0)
        hx, cx, shown, pane, header = caps.geometry(100, 30, a.columns)
        self.assertIn(";7m", bare[1 + header + a.row - a.top], "the cursor row reversed")
        self.assertNotIn(";7m", bare[2 + header + a.row - a.top])


class Output(unittest.TestCase):
    def run_main(self, *argv):
        out = io.StringIO()
        with redirect_stdout(out):
            status = cli.main(list(argv))
        return status, out.getvalue()

    def test_text_json_and_dump(self):
        status, out = self.run_main()
        lines = out.splitlines()
        self.assertEqual(status, 0)
        self.assertEqual(len(lines), 1 + len(TREE.programs))
        f = json.loads(self.run_main("--json")[1])
        self.assertEqual(len(f["programs"]), len(TREE.programs))
        router = next(p for p in f["programs"] if p["name"] == "input_router")
        self.assertEqual(router["caps"], "0001000000018")
        self.assertEqual(router["required_names"], ["IPC", "MEMORY", "INPUT_CONSUMER"])
        self.assertEqual(self.run_main("--dump", "80x24")[1].splitlines()[0][:5], " caps")
        self.assertEqual(self.run_main("--dump", "8x")[0], 64)
        self.assertEqual(self.run_main("--nope")[0], 64)


class Walk(unittest.TestCase):
    def test_a_walk_on_a_pseudo_terminal(self):
        try:
            for one in os.openpty():
                os.close(one)
        except OSError:
            self.skipTest("no pseudo-terminal in this sandbox")
        pid, fd = pty.fork()
        if pid == 0:
            os.environ.update({"TERM": "xterm-256color", "LANG": "C.UTF-8", "NONOS_CONFIG_DIR": tempfile.mkdtemp()})
            os.chdir(TOOLS)
            os.execv(sys.executable, [sys.executable, "-B", "-m", "nonos_scope"])
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
        text, out = codecs.getincrementaldecoder("utf-8")("replace"), ""

        def until(word):
            nonlocal out
            limit = time.time() + 20
            while word not in out and time.time() < limit:
                if select.select([fd], [], [], 0.2)[0]:
                    try:
                        out += text.decode(os.read(fd, 65536))
                    except OSError:
                        break
            return word in out

        try:
            self.assertTrue(until("caps"), out[-400:])
            os.write(fd, b"\x1b[B\x1b[C c")
            self.assertTrue(until("sorted"))
            os.write(fd, b":q!\r")
            _, status = os.waitpid(pid, 0)
            self.assertEqual(os.waitstatus_to_exitcode(status), 0)
        finally:
            try:
                os.kill(pid, 9)
            except OSError:
                pass
            os.close(fd)


if __name__ == "__main__":
    unittest.main()
