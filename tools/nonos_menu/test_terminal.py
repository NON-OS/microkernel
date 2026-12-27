# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The menu on a real pseudo-terminal: keys, a window that changes, a build
that runs behind it, a target run and come back from, and the terminal left as
it was found by a key, an error, a signal, Ctrl-C and Ctrl-Z."""

import codecs
import fcntl
import os
import pty
import re
import select
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time
import unittest

from nonos_menu import processes

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The menu on the sample catalogue, as __main__ starts it on the tree. The
# parent holds the terminal and prints how its mode compares, as a shell would
# see it; the menu is a job of its own, so that Ctrl-Z can stop it.
DRIVER = '''
import os, signal, sys, termios
sys.path.insert(0, sys.argv[1])
from nonos_menu import loop, sample, terminal
def menu():
    a = sample.app(path=os.path.join(sys.argv[2], "config"), root=sys.argv[2])
    t = terminal.Terminal()
    if sys.argv[3] == "crash":
        def broken(app, key):
            raise ValueError("a page broke")
        loop.press = broken
    try:
        with t:
            loop.loop(a, t)
    except terminal.Ended as e:
        return 128 + e.number
    except KeyboardInterrupt:
        return 130
    return 0
say = lambda *words: os.write(1, (" ".join(map(str, words)) + "\\n").encode())      # whole, beside the menu
PENDIN = 0x20000000 if sys.platform == "darwin" else 0      # set by the kernel on the way out of raw mode, not a setting
def mode():
    a = termios.tcgetattr(0)
    a[3] &= ~PENDIN
    return a
before = mode()
signal.signal(signal.SIGTSTP, signal.SIG_DFL)      # a shell without job control hands it down ignored
signal.signal(signal.SIGTTOU, signal.SIG_IGN)
pid = os.fork()
if pid == 0:
    os.setpgid(0, 0)
    os.tcsetpgrp(0, os.getpgrp())
    signal.signal(signal.SIGTTOU, signal.SIG_DFL)
    try:
        sys.stdout.flush()
        code = menu()
    except BaseException as e:
        say("error:", e)
        code = 1
    os._exit(code)
say("menu is", pid)
while True:
    _, status = os.waitpid(pid, os.WUNTRACED)
    os.tcsetpgrp(0, os.getpgrp())
    say("mode", "kept" if mode() == before else "changed")
    if not os.WIFSTOPPED(status):
        break
    say("stopped")
    sys.stdin.readline()
    os.tcsetpgrp(0, pid)
    os.killpg(pid, signal.SIGCONT)
say("status", os.waitstatus_to_exitcode(status))
'''
MAKE = '''#!/bin/sh
echo "stub make: $*, flags ${MAKEFLAGS:-none}"
if [ "$1" = image ]; then
    echo "Parts to build: 2"
    echo "Signing app.clock capsule manifest..."
    [ -e slow ] && echo $$ > make.pid && sleep 60
    echo "Signing vfs capsule manifest..."
    echo "Building kernel (stub)"
    [ -e bad ] && exit 2
    exit 0
fi
[ "$1" = check ] || exit 0
trap "" INT
kill -INT 0
sleep 0.1
exit 3
'''
FIRST = "What are you building?"
KITTY = b"\x1b_Gi=7999;OK\x1b\\\x1b[6;18;9t\x1bP1$r0;48;2;1;2;3m\x1b\\\x1b[?62;c"


def alive(pid):
    """Whether a process still runs, after some time to end."""
    for _ in range(100):
        state = processes.state_of(pid)
        if not state or state.startswith("Z"):
            return False
        time.sleep(0.05)
    return True


class Menu(unittest.TestCase):
    def setUp(self):
        try:
            for fd in os.openpty():
                os.close(fd)
        except OSError:
            self.skipTest("no pseudo-terminal in this sandbox")
        d = tempfile.TemporaryDirectory(prefix="with spaces ")
        self.addCleanup(d.cleanup)
        self.dir, self.out = d.name, ""
        with open(os.path.join(d.name, "make"), "w", encoding="utf-8") as f:
            f.write(MAKE)
        os.chmod(f.name, 0o755)

    def start(self, how="", size=(80, 24), **env):
        pid, fd = pty.fork()
        if pid == 0:
            os.environ.update({"TERM": "xterm-256color", "MAKEFLAGS": "w", "LANG": "C.UTF-8", **env})
            os.environ["PATH"] = self.dir + os.pathsep + os.environ["PATH"]
            time.sleep(0.05)
            os.execv(sys.executable, [sys.executable, "-B", "-c", DRIVER, TOOLS, self.dir, how])
        self.pid, self.fd, self.text = pid, fd, codecs.getincrementaldecoder("utf-8")("replace")
        self.addCleanup(self.end, pid, fd)
        self.resize(size)

    @staticmethod
    def end(pid, fd):
        try:
            os.kill(pid, signal.SIGKILL)
        except OSError:
            pass
        os.close(fd)
        os.waitpid(pid, 0)

    def resize(self, size):
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", size[1], size[0], 0, 0))

    def until(self, text, after=0):
        """Read until `text` is in the output from `after` on; the place after it."""
        limit = time.time() + 30
        while time.time() < limit:
            at = self.out.find(text, after)
            if at >= 0:
                return at + len(text)
            if select.select([self.fd], [], [], 0.2)[0]:
                try:
                    data = os.read(self.fd, 65536)
                except OSError:
                    break
                self.out += self.text.decode(data)
        self.fail(f"no {text!r} in {self.out[-1500:]!r}")

    def screen(self):
        """The rows a person sees, the picture left out."""
        rows = {}
        for part in re.split(r"(?=\x1b\[\d+;1H|\x1b\[2J|\x1b\[\?1049)", self.out):
            at = re.match(r"\x1b\[(\d+);1H", part)
            if part.startswith(("\x1b[2J", "\x1b[?1049")):
                rows = {}
            elif at:
                text = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b_[^\x1b]*\x1b\\", "", part[at.end():])
                rows[int(at.group(1))] = re.sub("[▘▝▀▖▌▞▛▗▚▐▜▄▙▟]", " ", text)
        return "\n".join(rows[y].rstrip() for y in sorted(rows))

    def see(self, text, gone=False):
        """Read until `text` is on the screen, or, with `gone`, is not."""
        limit = time.time() + 30
        while (text in self.screen()) == gone:
            if time.time() > limit:
                self.fail(f"{'still ' if gone else 'no '}{text!r} on\n{self.screen()}")
            if select.select([self.fd], [], [], 0.2)[0]:
                try:
                    self.out += self.text.decode(os.read(self.fd, 65536))
                except OSError:
                    limit = 0

    def send(self, keys_):
        os.write(self.fd, keys_)

    def left(self, status):
        """The menu ended with `status`, gave the page back and kept the mode."""
        self.until(f"status {status}\r\n")
        self.assertIn("mode kept", self.out)
        self.assertEqual(self.out.count("\x1b[?1049h"), self.out.count("\x1b[?1049l"))
        self.assertGreater(self.out.rfind("\x1b[?25h"), self.out.rfind("\x1b[?25l"), "the cursor is back")
        self.assertGreater(self.out.rfind("\x1b[?7h"), self.out.rfind("\x1b[?7l"), "lines wrap")

    def menu_pid(self):
        self.until("\n", self.until("menu is "))
        return int(re.search(r"menu is (\d+)", self.out).group(1))

    def begin(self, *args, **env):
        self.start(*args, **env)
        self.see(FIRST)

    def test_keys_change_and_save_the_choice(self):
        self.begin()
        self.send(b"\r")
        self.see("18 of 21 on")
        self.send(b"\x1b[B\x1bOB\x1bOB")           # an arrow in both of its forms
        self.send(b" ")
        self.see("19 of 21 on")
        self.send(b"s")
        self.see("Saved in config")
        self.send(b"q")
        self.left(0)
        with open(os.path.join(self.dir, "config"), encoding="utf-8") as f:
            slugs = next(line for line in f if line.startswith("NONOS_CUSTOM_SLUGS := ")).split()
        self.assertIn("clock", slugs)
        self.assertEqual(sorted(os.listdir(self.dir)), ["config", "make"], "nothing is left beside it")

    def test_a_new_window_size_is_drawn_whole(self):
        self.begin()
        for w, h in ((120, 36), (100, 30), (240, 70), (80, 24)):
            self.resize((w, h))
            self.rows(h)
            self.see(FIRST)
        self.resize((40, 10))
        self.see("this is 40 by 10.")
        self.resize((80, 24))
        self.see(FIRST)
        self.send(b"q")
        self.left(0)

    def rows(self, h):
        limit = time.time() + 30
        while self.screen().count("\n") != h - 1 and time.time() < limit:
            if select.select([self.fd], [], [], 0.2)[0]:
                self.out += self.text.decode(os.read(self.fd, 65536))
        self.assertEqual(self.screen().count("\n"), h - 1)

    def build(self, *files):
        for name in files:
            open(os.path.join(self.dir, name), "w", encoding="utf-8").close()
        self.begin()
        self.send(b"\r")
        self.see("18 of 21 on")
        self.send(b"\x1b[Z\x1b[B\r")                    # the last page of the rail, its second row

    def test_a_build_runs_behind_the_menu(self):
        self.build()
        self.see("Your image is ready")
        self.assertNotIn("stub make", self.screen(), "its lines are in the log")
        self.send(b"l")
        self.see("stub make: image, flags none")
        self.send(b"\x1b")
        self.see("Your image is ready")
        self.send(b"\x1bq")
        self.left(0)
        with open(os.path.join(self.dir, "target/make-image.log"), encoding="utf-8") as f:
            self.assertIn("Building kernel (stub)", f.read())

    def test_a_build_that_fails_says_so_and_is_no_image(self):
        self.build("bad")
        self.see("It did not build")
        self.send(b"\x1bq")
        self.left(0)
        self.assertFalse(os.path.exists(os.path.join(self.dir, "target/menu-record.json")))

    def test_a_terminal_that_closes_during_a_build_ends_the_build(self):
        for how in ("ask", "close"):
            with self.subTest(how):
                self.out = ""
                self.build("slow")
                self.see("1 of 2")
                with open(os.path.join(self.dir, "make.pid"), encoding="ascii") as f:
                    child = int(f.read())
                if how == "ask":
                    self.send(b"\x03")
                    self.see("Stop the build?")
                    self.send(b"y")
                    self.see("Stopped")
                    self.send(b"\x1bq")
                    self.left(0)
                else:
                    os.kill(self.menu_pid(), signal.SIGHUP)
                    self.left(128 + signal.SIGHUP)
                self.assertFalse(alive(child), how)

    def test_a_target_runs_outside_the_menu_and_comes_back(self):
        self.begin()
        self.send(b"\r/check the source\r")
        self.see("Check the source")
        self.send(b"\r")
        at = self.until("stub make: check, flags none")
        self.assertIn("\x1b[?1049l", self.out[:at], "the screen is left before it starts")
        self.until("It ended with exit status 3.")       # its Ctrl-C ended neither the menu nor the wait
        self.until("Press Enter to go back to the menu.")
        self.send(b"\r")
        self.see("Ended with 3")
        self.send(b"q")
        self.left(0)

    def test_ctrl_c_leaves_at_once(self):
        self.begin()
        self.send(b"\x03")
        self.left(130)

    def test_a_paste_changes_nothing_and_does_not_leave(self):
        self.begin()
        self.assertIn("\x1b[?2004h", self.out)
        self.send(b"\r")
        self.see("18 of 21 on")
        self.send(b"\x1b[200~ make clean\rsq\r\x1b[201~")
        self.send(b"\x1b[B")
        self.see("18 of 21 on")
        self.send(b"q")
        self.left(0)
        self.assertEqual(os.listdir(self.dir), ["make"])
        self.assertIn("\x1b[?2004l", self.out)

    def test_ctrl_c_asks_before_a_change_is_lost(self):
        self.begin()
        self.send(b"\r")
        self.see("18 of 21 on")
        self.send(b"\x1bOB\x1bOB\x1bOB ")
        self.see("19 of 21 on")
        self.send(b"\x03")
        self.see("Save your choice?")
        self.send(b"n")
        self.left(0)

    def test_a_signal_or_a_broken_page_gives_the_terminal_back(self):
        for number in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
            with self.subTest(number):
                self.out = ""
                self.begin()
                os.kill(self.menu_pid(), number)
                self.left(128 + number)
        self.out = ""
        self.begin("crash")
        self.send(b"x")
        at = self.until("error: a page broke")
        self.assertIn("\x1b[?1049l", self.out[:at], "the message is on the plain terminal")
        self.left(1)

    def test_ctrl_z_stops_the_job_and_fg_brings_the_menu_back(self):
        self.begin()
        self.send(b"\x1a")
        at = self.until("stopped")
        self.assertIn("mode kept", self.out[:at])
        self.send(b"\n")
        self.see(FIRST)
        self.send(b"q")
        self.left(0)

    def test_pictures_are_sent_to_a_terminal_that_shows_them_and_taken_away(self):
        self.start(size=(120, 34))
        self.until("\x1b[c")
        self.send(KITTY)
        self.until("\x1b_Ga=p,i=7001")
        self.send(b"\r")
        self.see("Space")
        self.send(b"\x1a")
        self.gone(self.until("stopped"))
        self.send(b"\n")
        self.until("\x1b[c", len(self.out) - 1)
        self.send(KITTY + b"q")
        self.left(0)
        self.gone(len(self.out))

    def gone(self, end):
        """Every picture sent up to `end` was deleted after it was sent."""
        out = self.out[:end]
        sent = set(re.findall(r"\x1b_G[^;\x1b]*?a=t[^;\x1b]*?i=(\d+)", out))
        self.assertTrue(sent)
        for number in sent:
            last = max(m.start() for m in re.finditer(rf"\x1b_G[^;\x1b]*?i={number}\b[^\x1b]*", out))
            self.assertIn("a=d,d=I", out[last:last + 40], number)

    def test_no_colour_sends_none(self):
        self.begin(NO_COLOR="1")
        self.send(b"q")
        self.left(0)
        codes = set(";".join(re.findall(r"\x1b\[([0-9;]*)m", self.out)).split(";"))
        self.assertLessEqual(codes, {"", "0", "1", "4", "7"})


if __name__ == "__main__":
    unittest.main()
