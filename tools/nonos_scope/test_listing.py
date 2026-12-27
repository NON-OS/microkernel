# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The listing of a program made as bytes here: the gate and the clock
reader of input_router at their own addresses, a wrapper libc names, one it
does not, a call the manifest refuses and a site with no immediate tag. It is
read by the pinned llvm-objdump, or by its recording (replay.py) where that is
not installed; a person without it is told so and caps still draws."""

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
from unittest import mock

from nonos_menu.canvas import Canvas
from nonos_inspect import disasm

from nonos_scope import __main__ as cli
from nonos_scope import listing, look, model, replay, screens
from nonos_scope.app import Scope

ROOT = Path(__file__).resolve().parents[2]
TEXT = 0x9010
BSS, BSS_SIZE = 0xF000, 0x1000
MISP, MDBG, MMAP = 0x5053494D, 0x4742444D, 0x50414D4D

# The gate of input_router (mov rax, rdi ... syscall; ret) and its clock reader, as built.
GATE = bytes.fromhex("4889f84889f74889d64889ca4d89c24d89c84c8b4c24080f05c3")
CLOCK = bytes.fromhex(
    "554889e54883ec10488b3d815800004885ff743c4883ff010f8480000000be07000000e8a80000004883f801740f48c705575800000100"
    "0000a801746148b8ffffffffffffff7f4839c2480f42c2eb6c48c7042400000000bf4d43504731f631d231c94531c04531c9e8d2f1ffff"
    "4889c74885c00f9fc0f7c7ff0f00000f94c184c8740f48893d055800004883ff01758deb0b48c705f25700000100000048c70424000000"
    "00bf4d4d4f4e31f631d231c94531c04531c9e884f1ffff4883c4105dc3")


def call(at, target):
    return b"\xe8" + struct.pack("<i", target - (at + 5))


def text():
    """.text from TEXT: the gate, the entry at 0x9100, the clock reader at
    0x9dd0, what it calls at 0x9ea0, then the wrappers at 0x9fe0, 0xa000 and 0xa020."""
    out = bytearray(b"\xcc" * 0x1030)
    def at(addr, code):
        out[addr - TEXT:addr - TEXT + len(code)] = code
    at(0x9010, GATE)
    entry = b""
    for target in (0x9dd0, 0x9fe0, 0xa000, 0xa020, 0xa030):
        entry += call(0x9100 + len(entry), target)
    at(0x9100, entry + b"\xc3")
    at(0x9dd0, CLOCK)
    at(0x9ea0, b"\x31\xc0\xc3")
    at(0x9fe0, b"\xbf" + struct.pack("<I", MISP) + call(0x9fe5, 0x9010) + b"\xc3")      # mk_ipc_send_to_pid
    at(0xa000, call(0xa000, 0x9ea0) + b"\xbf" + struct.pack("<I", MMAP) + call(0xa00a, 0x9010) + b"\xc3")   # makes another call
    at(0xa020, b"\xbf" + struct.pack("<I", MDBG) + call(0xa025, 0x9010) + b"\xc3")      # mk_debug, needs Debug
    at(0xa030, b"\x89\xf7" + call(0xa032, 0x9010) + b"\xc3")                           # the tag from esi
    return bytes(out)


def image(code=None):
    """An ELF64 shared object: .text at TEXT in one loaded segment, .bss at BSS."""
    code = text() if code is None else code
    shstr = b"\0.text\0.shstrtab\0.bss\0"
    text_off = 0x1000
    str_off = text_off + len(code)
    sh_off = (str_off + len(shstr) + 7) & ~7
    out = bytearray(b"\x7fELF\x02\x01\x01" + b"\0" * 9)
    out += struct.pack("<HHIQQQIHHHHHH", 3, 62, 1, 0x9100, 64, sh_off, 0, 64, 56, 2, 64, 4, 2)
    out += struct.pack("<IIQQQQQQ", 1, 5, text_off, TEXT, TEXT, len(code), len(code), 0x1000)
    out += struct.pack("<IIQQQQQQ", 1, 6, 0, BSS, BSS, 0, BSS_SIZE, 0x1000)
    out += b"\0" * (text_off - len(out)) + code + shstr
    out += b"\0" * (sh_off - len(out))
    out += b"\0" * 64
    out += struct.pack("<IIQQQQIIQQ", 1, 1, 6, TEXT, text_off, len(code), 0, 0, 16, 0)
    out += struct.pack("<IIQQQQIIQQ", 7, 3, 0, 0, str_off, len(shstr), 0, 0, 1, 0)
    out += struct.pack("<IIQQQQIIQQ", 17, 8, 3, BSS, sh_off, BSS_SIZE, 0, 0, 16, 0)
    return bytes(out)


class Made(model.Tree):
    """This tree, with input_router built as image() and granted `caps` by its Capsule.mk."""

    def __init__(self, caps=0x18, built=True, env=None, code=None):
        super().__init__(env=env)
        self.dir = Path(tempfile.mkdtemp())
        self.path = self.dir / "input_router"
        self.path.write_bytes(image(code))
        (self.dir / "Capsule.mk").write_text(f"CAPSULE_BIN_NAME := input_router\nCAPSULE_REQUIRED_CAPS := {caps:#x}\n",
                                             encoding="utf-8")
        self.made = built

    def built(self, program):
        return self.path if self.made and program.name == "input_router" else super().built(program)

    def manifest(self, program):
        return self.dir / "Capsule.mk" if program.name == "input_router" else super().manifest(program)


def installed():
    try:
        return disasm.find(ROOT)
    except disasm.Missing:
        return None


PINNED = installed()
if not PINNED:
    os.environ["NONOS_OBJDUMP"] = replay.tool()


def opened(tree=None, where=None):
    app = Scope(tree or Made())
    app.path = os.path.join(tempfile.mkdtemp(), "config")
    app.open(next(p for p in app.tree.programs if p.name == "input_router"))
    if where:
        app.listing.jump(where, app)
    return app


def drawn(app, w, h):
    app.size = (w, h)
    cv = Canvas(w, h)
    screens.draw(cv, app)
    return cv.flat()


class Recording(unittest.TestCase):
    def made(self, code):
        path = Path(tempfile.mkdtemp()) / "input_router"
        path.write_bytes(image(code))
        return path

    @unittest.skipUnless(PINNED, "the pinned llvm-objdump is not installed")
    def test_the_recording_is_what_the_pinned_tool_prints(self):
        from nonos_scope.test_graph import looped
        for code in (text(), looped()):
            path = self.made(code)
            self.assertEqual(disasm.run(path, ROOT, {"NONOS_OBJDUMP": replay.tool()}),
                             disasm.run(path, ROOT, {"NONOS_OBJDUMP": PINNED}))

    def test_bytes_with_no_recording_are_refused(self):
        code = bytearray(text())
        code[0x9ea0 - TEXT] = 0x90
        with self.assertRaisesRegex(RuntimeError, "no recording of the bytes at 0x9ea0"):
            disasm.run(self.made(bytes(code)), ROOT, {"NONOS_OBJDUMP": replay.tool()})


class Code(unittest.TestCase):
    def test_functions_are_named_from_libc_and_never_by_guess(self):
        c = opened().listing.code
        self.assertEqual([(f.addr, f.name) for f in c.funcs],
                         [(0x9010, "mk_call"), (0x9100, "sub_9100"), (0x9dd0, "sub_9dd0"),
                          (0x9ea0, "sub_9ea0"), (0x9fe0, "mk_ipc_send_to_pid"), (0xa000, "sub_a000"),
                          (0xa020, "mk_debug"), (0xa030, "sub_a030")])

    def test_the_clock_reader_holds_its_counts(self):
        c = opened().listing.code
        f = c.by_addr[0x9dd0]
        self.assertEqual((f.last - f.first, f.size), (50, 194))
        self.assertEqual([c.where(a) for a in c.refs[0x9dd0]], ["sub_9100"])
        self.assertEqual(sorted(c.labels & set(range(f.addr, f.end))),
                         [0x9dee, 0x9e0d, 0x9e20, 0x9e63, 0x9e6e, 0x9e8c])
        sites = [(c.where(s.addr), c.call_of(s.tag).call) for s in c.found.sites if f.addr <= s.addr < f.end]
        self.assertEqual(sites, [("sub_9dd0+0x69", "mk_clock_page"), ("sub_9dd0+0xb7", "mk_time_monotonic")])

    def test_a_call_the_manifest_does_not_grant_is_amber_and_named_eperm(self):
        app = opened(where="mk_debug+0x5")
        cv = drawn(app, 150, 46)
        line = next(y for y in range(cv.h) if "MDBG debug EPERM mk_debug(" in cv.lines()[y])
        row = cv.lines()[line]
        x = row.index("debug EPERM")
        self.assertEqual(cv.cells[line][x][1], "amber")
        self.assertEqual(cv.cells[line][row.index("MDBG")][1], "accent")
        pane = [l[150 - listing.RIGHT:] for l in cv.lines()]
        self.assertIn("MDBG  mk_debug", "\n".join(pane))
        self.assertTrue(any(l.rstrip().endswith("debug EPERM") for l in pane))
        self.assertTrue(any(l.rstrip().endswith("ipc") and "MISP" in l for l in pane))
        granted = drawn(opened(Made(caps=0x118), "mk_debug+0x5"), 150, 46)
        self.assertNotIn("EPERM", "\n".join(granted.lines()))
        self.assertNotIn("amber", {cell[1] for row in granted.cells for cell in row})

    def test_the_arguments_of_a_call_come_from_the_abi(self):
        c = opened().listing.code
        words = lambda addr: "".join(t for t, _ in listing.insn_parts(c, c.index(addr), 8))
        self.assertIn("MDBG debug EPERM mk_debug(tag, tag_len)", words(0xa025))
        self.assertTrue(words(0x9e39).endswith("MCPG mk_clock_page()"))

    def test_a_site_with_no_immediate_tag_marks_the_list_not_complete(self):
        lines = drawn(opened(), 150, 46).lines()
        pane = "\n".join(l[150 - listing.RIGHT:] for l in lines)
        self.assertIn("unknown 1  not complete", pane)
        self.assertIn("a032  mov edi, esi", pane)


class Screen(unittest.TestCase):
    def test_every_size_draws_the_cursor_its_bytes_and_the_bars(self):
        for w, h in ((80, 24), (100, 30), (150, 46), (200, 60)):
            app = opened(where="sub_9dd0+0x58")
            cv = drawn(app, w, h)
            self.assertEqual(cv.faults, [], (w, h))
            lines = cv.lines()
            y = next(y for y, l in enumerate(lines) if "00009e28" in l)
            x = lines[y].index("00009e28")
            self.assertEqual(cv.cells[y][x][1], "accent", (w, h))
            self.assertIn("cursor", cv.toned(x, y))
            self.assertIn("mov     edi, 0x4750434d   ; MCPG", lines[y])
            insn = app.listing.code.insns[app.listing.at]
            hy = next(r for r, l in enumerate(lines) if "── hex" in l)
            lit = [cv.cells[r][c][0] for r in range(hy + 1, h - 1) for c in range(w) if cv.cells[r][c][1] == "accent"
                   and cv.cells[r][c][0] != " "]
            self.assertEqual("".join(lit), insn.raw.hex(), (w, h))
            self.assertTrue(lines[0].startswith(" listing  input_router  sub_9dd0"))
            self.assertIn(f".text+{0x9e28 - TEXT:#x}", lines[-1])
            self.assertIn("insns", lines[-1]) if w >= 100 else None
            head = drawn(opened(where="sub_9dd0"), w, h).lines()
            self.assertEqual(len([l for l in head if "sub_9dd0  194 bytes  xrefs sub_9100" in l]), 1, (w, h))

    def test_the_left_pane_lists_the_functions_and_marks_the_one_open(self):
        cv = drawn(opened(where="mk_debug"), 150, 46)
        lines = cv.lines()
        y = next(y for y, l in enumerate(lines) if l.startswith(" mk_debug "))
        self.assertIn("cursor", cv.toned(2, y))
        self.assertRegex(lines[y][:listing.LEFT], r"mk_debug\s+a020\s+11")


class Keys(unittest.TestCase):
    def test_enter_follows_x_lists_callers_and_esc_goes_back(self):
        app = opened()
        lst = app.listing
        self.assertEqual(lst.code.insns[lst.at].addr, 0x9100, "it opens at the entry")
        app.press("enter")
        self.assertEqual(lst.func().name, "sub_9dd0")
        app.press("x")
        self.assertEqual([lst.code.where(a) for a in lst.xrefs], ["sub_9100"])
        self.assertIn("xrefs sub_9dd0", drawn(app, 150, 46).lines()[1])
        app.press("esc")
        self.assertIsNone(lst.xrefs)
        for k in "g" + "mk_debug":
            app.press(k)
        app.press("enter")
        self.assertEqual(lst.func().name, "mk_debug")
        app.press("x")
        app.press("enter")
        self.assertEqual(lst.code.where(lst.code.insns[lst.at].addr), "sub_9100+0xf")
        for _ in range(3):
            app.press("esc")
        self.assertEqual(lst.code.insns[lst.at].addr, 0x9100)
        app.press("esc")
        self.assertEqual(app.screen, "caps")
        for k in "/input_router":
            app.press(k)
        app.press("enter")
        app.press("enter")
        self.assertEqual(app.screen, "listing")

    def test_x_on_a_label_lists_the_jumps_to_it(self):
        app = opened(where="loc_9e20")
        app.press("x")
        lst = app.listing
        self.assertEqual([lst.code.where(a) for a in lst.xrefs], ["sub_9dd0+0x12"])
        app.press("enter")
        self.assertEqual(lst.code.insns[lst.at].addr, 0x9de2)

    def test_a_name_the_listing_has_not_and_an_instruction_with_no_target(self):
        app = opened(where="sub_9dd0")
        for k in "gnowhere":
            app.press(k)
        app.press("enter")
        self.assertTrue(app.bad and "no nowhere" in app.message)
        app.press("enter")
        self.assertEqual(app.message, "no target")
        app.press("down")
        app.press("down")
        app.press("up")
        self.assertEqual(app.listing.code.insns[app.listing.at].addr, 0x9dd1)


class Without(unittest.TestCase):
    def test_a_program_not_built_says_so_and_the_command(self):
        cv = drawn(opened(Made(built=False, env={"CARGO_TARGET_DIR": tempfile.mkdtemp()})), 100, 30)
        text = "\n".join(cv.lines())
        self.assertIn("not built", text)
        self.assertIn("make image", text)
        self.assertEqual(cv.faults, [])

    def test_no_disassembler_is_named_and_caps_still_draws(self):
        bare = tempfile.mkdtemp()
        app = opened(Made(env={"RUSTUP_HOME": bare, "HOME": bare}))
        text = "\n".join(drawn(app, 100, 30).lines())
        self.assertIn("llvm-objdump  not installed", text)
        self.assertIn("rustup component add llvm-tools-preview --toolchain " + disasm.channel(ROOT), text)
        app.press("esc")
        self.assertEqual(app.screen, "caps")
        self.assertTrue(drawn(app, 100, 30).lines()[0].startswith(" caps"))


class Colours(unittest.TestCase):
    def test_with_no_colour_the_cursor_is_reversed_and_a_refusal_underlined(self):
        cv = drawn(opened(where="mk_debug+0x5"), 150, 46)
        bare = look.rows(cv, 0)
        y = next(y for y, l in enumerate(cv.lines()) if "0000a025" in l)
        self.assertIn(";7m", bare[y])
        self.assertRegex(bare[y], r"\x1b\[0[;0-9]*;4m debug EPERM")
        codes = set(";".join(re.findall(r"\x1b\[([0-9;]*)m", "".join(bare))).split(";"))
        self.assertLessEqual(codes, {"", "0", "1", "4", "7"})


def built_dir():
    """A CARGO_TARGET_DIR holding image() where a build of input_router puts it."""
    d = Path(tempfile.mkdtemp())
    out = d / model.TARGET / "release"
    out.mkdir(parents=True)
    (out / "input_router").write_bytes(image())
    return d


class Output(unittest.TestCase):
    def run_main(self, *argv):
        out = io.StringIO()
        with mock.patch.dict(os.environ, {"CARGO_TARGET_DIR": str(built_dir())}), \
                mock.patch.object(model.Tree, "built", lambda self, p: Path(self.env["CARGO_TARGET_DIR"]) / model.TARGET / "release" / p.name
                                  if p.name == "input_router" else None), redirect_stdout(out):
            status = cli.main(list(argv))
        return status, out.getvalue()

    def test_json_text_dump_and_wrong_words(self):
        status, out = self.run_main("listing", "input_router", "--json")
        f = json.loads(out)
        self.assertEqual(status, 0)
        clock = next(x for x in f["functions"] if x["name"] == "sub_9dd0")
        self.assertEqual((clock["insns"], clock["size"], clock["xrefs"]), (50, 194, ["sub_9100"]))
        self.assertFalse(f["complete"])
        self.assertEqual([c["call"] for c in f["calls"] if c["refused"]], ["mk_debug"])
        status, out = self.run_main("listing", "input_router")
        self.assertIn("sub_9dd0  194 bytes  xrefs sub_9100", out)
        self.assertIn("00009e28  bf 4d 43 50 47 ", out)
        status, out = self.run_main("listing", "input_router", "sub_9dd0", "--dump", "100x30")
        self.assertTrue(out.splitlines()[0].startswith(" listing  input_router  sub_9dd0"))
        self.assertEqual(self.run_main("listing", "nothing")[0], 64)
        self.assertEqual(self.run_main("listing", "input_router", "nowhere")[0], 64)
        self.assertEqual(self.run_main("listing")[0], 64)


class Walk(unittest.TestCase):
    def test_caps_enter_x_esc_and_out_on_a_pseudo_terminal(self):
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
            os.execv(sys.executable, [sys.executable, "-B", "-m", "nonos_scope"])
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
        text, seen = codecs.getincrementaldecoder("utf-8")("replace"), [""]

        def until(word):
            limit = time.time() + 20
            while word not in seen[0] and time.time() < limit:
                if select.select([fd], [], [], 0.2)[0]:
                    try:
                        seen[0] += text.decode(os.read(fd, 65536))
                    except OSError:
                        break
            found = word in seen[0]
            seen[0] = ""
            return found

        try:
            self.assertTrue(until("caps"))
            os.write(fd, b"/input_router\r\r")
            self.assertTrue(until("listing"))
            os.write(fd, b"x")
            self.assertTrue(until("xrefs"))
            os.write(fd, b"\x1b")
            time.sleep(0.3)
            os.write(fd, b"\x1b")
            time.sleep(0.3)
            os.write(fd, b"\x1b")
            self.assertTrue(until(" caps "))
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
