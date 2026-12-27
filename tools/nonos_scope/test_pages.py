# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pages of the menu that was there, drawn in the look of the
instrument: every page of the rail and the loader, keys, tries and personal
pages at each size, their colours, :menu and :make, and a walk on a
pseudo-terminal from caps through the listing and the graph to a change, a
save and the start of make image."""

import codecs
import fcntl
import os
import pty
import select
import struct
import sys
import tempfile
import termios
import time
import unittest

from nonos_menu.app import App
from nonos_menu.canvas import Canvas
from nonos_menu.facts.index import RAIL
from nonos_menu.screens.frame import Grid
from nonos_menu.screens import screen

from nonos_scope import look, pages
from nonos_scope.app import Scope
from nonos_scope.test_caps import TREE
from nonos_scope.test_listing import ROOT, built_dir, objdump

SIZES = ((80, 24), (100, 30), (150, 46), (200, 60))
# The rail, and the pages the instrument was asked to keep: the loader, the keys, the tries, the personal settings.
NAMES = [n for n, _ in RAIL] + ["pick:loader", "key", "starts", "rights", "development", "command", "saved"]


def menu():
    m = App(TREE.cat, str(TREE.root), TREE.version, path=os.path.join(tempfile.mkdtemp(), "config"), refused=lambda *_: [])
    m.stage = "page"
    return m


def drawn(m, w, h):
    cv = Canvas(w, h)
    screen(cv, m)
    pages.overlay(cv, m, Scope(TREE))
    return cv


class Look(unittest.TestCase):
    def test_every_page_has_the_bars_of_the_instrument_and_not_its_old_head(self):
        for name in NAMES:
            for w, h in SIZES:
                m = menu()
                m.open(name)
                cv = drawn(m, w, h)
                lines = cv.flat().lines()
                self.assertEqual(cv.faults, [], (name, w, h))
                self.assertTrue(lines[0].startswith(f" menu  {m.page().title.lower()}"), (name, w, h, lines[0]))
                star = "*" if m.unsaved else ""
                self.assertTrue(lines[0].rstrip().endswith(f"{TREE.version}  {m.title}{star}  {TREE.arch}"), (name, lines[0]))
                rows = len(m.page().rows)
                self.assertTrue(lines[-1].rstrip().endswith(f"1/{rows}" if rows else "-"), (name, w, h, lines[-1]))
                self.assertNotIn("NØNOS", "\n".join(lines[:3]), (name, w, h))
                self.assertEqual(lines[Grid(w, h).keys].strip(), "", (name, w, h, "the line of keys gives way"))
                self.assertIn("bar", cv.toned(0, 0))
                self.assertIn("bar", cv.toned(0, h - 1))

    def test_what_the_last_key_did_stands_in_the_bottom_bar(self):
        m = menu()
        m.open("build")
        m.say("nothing to save", bad=True)
        cv = drawn(m, 100, 30)
        line = cv.flat().lines()[-1]
        self.assertTrue(line.startswith(" nothing to save"))
        self.assertEqual(cv.cells[29][1][1], "amber")

    def test_the_roles_of_the_pages_take_the_colours_of_the_instrument(self):
        for old, new in (("paper", "white"), ("soft", "text"), ("mute", "dim"), ("on", "accent"), ("weak", "amber"), ("line", "dim")):
            for colours in (2 ** 24, 256, 16, 0):
                self.assertEqual(look.code(old, False, [], colours), look.code(new, False, [], colours), (old, colours))
        for colours in (2 ** 24, 256, 16, 0):
            self.assertEqual(look.code("soft", False, ["band"], colours), look.code("text", False, ["cursor"], colours))
            self.assertEqual(look.code("soft", False, ["panel"], colours), look.code("text", False, ["bar"], colours))


class Commands(unittest.TestCase):
    def scope(self):
        a = Scope(TREE)
        a.path = os.path.join(tempfile.mkdtemp(), "config")
        return a

    def typed(self, a, text):
        for k in text:
            a.press(k)
        a.press("enter")

    def test_menu_and_make_open_the_pages_and_wait_for_a_save(self):
        a = self.scope()
        self.typed(a, ":menu")
        self.assertEqual(a.opened, ("menu", ""))
        a = self.scope()
        self.typed(a, ":make image")
        self.assertEqual(a.opened, ("menu", "image"))
        a = self.scope()
        self.typed(a, ":make nowhere")
        self.assertTrue(a.bad and a.message.startswith("make image run usb"))
        self.assertIsNone(a.opened)
        a.row = next(i for i, p in enumerate(a.rows()) if p.slug not in a.choice.on)
        a.press(" ")
        self.typed(a, ":menu")
        self.assertIsNone(a.opened)
        self.assertIn("unsaved", a.message)

    def test_a_build_starts_once_the_rules_are_read_and_only_when_it_may(self):
        class Runs:
            def __init__(self, action):
                self.action, self.ran = action, []

            def run(self, m, target):
                self.ran.append(target)
                m.action = self.action

        acted = []
        for action, want in ((([["make", "image"]], "image"), ["image"]), (None, [])):
            m = menu()
            m.stage = "start"
            asked = iter([None, None, []])
            calls = []
            m.refusals = lambda: calls.append(1) or next(asked, [])
            runs = Runs(action)
            acted.clear()
            pages.start(m, "image", runs, lambda menu, terminal: acted.append(menu.action[1]), None)
            self.assertEqual((m.stage, runs.ran, acted), ("page", ["image"], want))
            self.assertEqual(len(calls), 3, "it waits while the rules of the kernel are read")


@unittest.skipUnless(objdump(), "the pinned llvm-objdump is not installed")
class Walk(unittest.TestCase):
    def test_caps_enter_x_space_esc_a_change_a_save_and_make_image(self):
        try:
            for one in os.openpty():
                os.close(one)
        except OSError:
            self.skipTest("no pseudo-terminal in this sandbox")
        target, fake = built_dir(), tempfile.mkdtemp()
        mark = os.path.join(fake, "made")
        with open(os.path.join(fake, "make"), "w", encoding="utf-8") as f:
            f.write(f'#!/bin/sh\necho "$@" >> "{mark}"\n')
        os.chmod(os.path.join(fake, "make"), 0o755)
        config = tempfile.mkdtemp()
        pid, fd = pty.fork()
        if pid == 0:
            os.environ.update({"TERM": "xterm-256color", "LANG": "C.UTF-8", "NONOS_CONFIG_DIR": config,
                               "CARGO_TARGET_DIR": str(target), "PATH": fake + os.pathsep + os.environ.get("PATH", "")})
            os.chdir(ROOT / "tools")
            os.execv(sys.executable, [sys.executable, "-B", "-m", "nonos_scope"])
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
        text, seen, last = codecs.getincrementaldecoder("utf-8")("replace"), [""], [""]

        def until(*words, wait=20):
            limit = time.time() + wait
            while not any(w in seen[0] for w in words) and time.time() < limit:
                if select.select([fd], [], [], 0.2)[0]:
                    try:
                        seen[0] += text.decode(os.read(fd, 65536))
                    except OSError:
                        break
            found = next((w for w in words if w in seen[0]), None)
            last[0], seen[0] = seen[0], ""
            return found

        def send(keys, pause=0.3):
            os.write(fd, keys)
            time.sleep(pause)

        try:
            self.assertTrue(until("caps"))
            send(b"/input_router\r\r")
            self.assertTrue(until("listing"))
            send(b"x")
            self.assertTrue(until("xrefs"))
            send(b" ")
            self.assertTrue(until("blocks"))
            for _ in range(3):
                send(b"\x1b")
            self.assertTrue(until("caps"))
            send(b"/hello\r")
            send(b" ")
            self.assertTrue(until("+hello", "-hello"))
            send(b":w\r")
            self.assertTrue(until("written"))
            send(b":make image\r")
            # make image either starts, or the page the menu shows says why this machine cannot build
            got = until("building", "not ready", "problem", wait=40)
            self.assertIsNotNone(got)
            if got == "building":
                self.assertTrue(os.path.exists(mark) and "image" in open(mark, encoding="utf-8").read())
            send(b"q", 1)
            self.assertTrue(until(" caps "), last[0][-2000:])
            send(b":q\r")
            until("was written", "was not changed", wait=5)
            status, limit = None, time.time() + 20
            while status is None and time.time() < limit:
                done, raw = os.waitpid(pid, os.WNOHANG)
                status = os.waitstatus_to_exitcode(raw) if done else None
                until("\0", wait=0.1)      # keep reading, so the last screen it writes never blocks it
            self.assertEqual(status, 0, last[0][-1500:])
        finally:
            try:
                os.kill(pid, 9)
            except OSError:
                pass
            os.close(fd)


if __name__ == "__main__":
    unittest.main()
