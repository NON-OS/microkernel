# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The menu on a real pseudo-terminal: keys, a window that changes, a target
run and come back from, and the terminal left as it was found by a key, an
error, a signal, Ctrl-C and Ctrl-Z."""

import fcntl
import os
import pty
import re
import select
import signal
import struct
import sys
import tempfile
import termios
import time
import unittest

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The menu on the sample catalogue, as __main__ starts it on the tree. The
# parent holds the terminal and prints how its mode compares, as a shell would
# see it; the menu is a job of its own, so that Ctrl-Z can stop it.
DRIVER = '''
import os, signal, sys, termios
sys.path.insert(0, sys.argv[1])
from nonos_menu import loop, sample, terminal, theme
def menu():
    a = sample.app(sys.argv[2])
    t = terminal.Terminal(theme.Theme.of())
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
mode = lambda: termios.tcgetattr(0)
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
[ "$1" = image ] || exit 0
trap "" INT
kill -INT 0
sleep 0.1
exit 3
'''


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
        self.pid, self.fd = pid, fd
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
                self.out += data.decode("utf-8", "replace")
        self.fail(f"no {text!r} in {self.out[-1500:]!r}")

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
        self.until("Build your image")
        self.until("\n", self.until("menu is "))
        return int(re.search(r"menu is (\d+)", self.out).group(1))

    def test_keys_change_and_save_the_choice(self):
        self.start()
        self.until("Build your image")
        self.send(b"3 ")
        self.until("1 unsaved")
        self.send(b"\x1b[B\x1bOB")           # an arrow in both of its forms
        self.send(b"s")
        self.until("saved to .nonos-config")
        self.send(b"q")
        self.left(0)
        with open(os.path.join(self.dir, ".nonos-config"), encoding="utf-8") as f:
            self.assertIn("NONOS_CUSTOM_SLUGS := clock compositor driver-bga policy terminal vfs\n", f.read())

    def test_a_new_window_size_is_drawn_whole(self):
        self.start()
        self.until("Build your image")
        after = len(self.out)
        self.resize((120, 36))
        self.until("\x1b[36;1H", after)
        after = len(self.out)
        self.resize((40, 10))
        self.until("This window is 40 by 10.", after)
        self.resize((80, 24))
        self.until("Build your image", after)
        self.send(b"q")
        self.left(0)

    def test_a_target_runs_outside_the_menu_and_comes_back(self):
        self.start()
        self.until("Build your image")
        self.send(b"\r")
        at = self.until("stub make: image, flags none")
        self.assertIn("\x1b[?1049l", self.out[:at], "the screen is left before it starts")
        self.until("make image: ended with exit status 3")   # its Ctrl-C ended neither the menu nor the wait
        self.until("Enter goes back to the menu.")
        self.send(b"\r")
        self.until("ended 3")
        self.send(b"q")
        self.left(0)

    def test_ctrl_c_leaves_at_once(self):
        self.start()
        self.until("Build your image")
        self.send(b"\x03")
        self.left(130)

    def test_a_signal_or_a_broken_page_gives_the_terminal_back(self):
        for number in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
            with self.subTest(number):
                self.out = ""
                self.start()
                os.kill(self.menu_pid(), number)
                self.left(128 + number)
        self.out = ""
        self.start("crash")
        self.until("Build your image")
        self.send(b"x")
        at = self.until("error: a page broke")
        self.assertIn("\x1b[?1049l", self.out[:at], "the message is on the plain terminal")
        self.left(1)

    def test_ctrl_z_stops_the_job_and_fg_brings_the_menu_back(self):
        self.start()
        self.until("Build your image")
        self.send(b"\x1a")
        at = self.until("stopped")
        self.assertIn("mode kept", self.out[:at])
        self.send(b"\n")
        self.until("Build your image", at)
        self.send(b"q")
        self.left(0)

    def test_no_colour_sends_none(self):
        self.start(NO_COLOR="1")
        self.until("Build your image")
        self.send(b"q")
        self.left(0)
        codes = set(";".join(re.findall(r"\x1b\[([0-9;]*)m", self.out)).split(";"))
        self.assertLessEqual(codes, {"0", "1", "4", "7"})


if __name__ == "__main__":
    unittest.main()
