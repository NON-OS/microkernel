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
"""starts.py: the programs a process of the Linux reference started, from
its strace -f output, held to test/starts.allowed of userland/nonos_r: the
first exec (the traced program), a failed exec and a thread are not
starts; an exec not allowed and a process that ran no program are."""

import os
import unittest

from nonos_r import starts

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ALLOWED = os.path.join(ROOT, "userland", "nonos_r", "test", "starts.allowed")
FIRST = '7 execve("/r/host-r-test", ["/r/host-r-test", "resume"], 0x7ff /* 20 vars */) = 0\n'
THREAD = '7 clone(child_stack=0x7f, flags=CLONE_VM|CLONE_THREAD|CLONE_SIGHAND) = 9\n'
PORT = """7 clone3({flags=CLONE_VM|CLONE_VFORK, exit_signal=SIGCHLD}, 88 <unfinished ...>
8 execve("/bin/sh", ["sh", "-c", "/usr/bin/which 'uname' 2>/dev/null"], 0x55 /* 20 vars */ <unfinished ...>
7 <... clone3 resumed>)             = 8
8 <... execve resumed>)             = 0
8 vfork( <unfinished ...>
10 execve("/usr/bin/which", ["/usr/bin/which", "uname"], 0x56 /* 20 vars */) = 0
8 <... vfork resumed>)              = 10
11 execve("/usr/local/bin/uname", ["uname", "-a"], 0x56 /* 20 vars */) = -1 ENOENT (No such file or directory)
11 execve("/usr/bin/uname", ["uname", "-a"], 0x56 /* 20 vars */) = 0
"""
RM = '12 execve("/bin/sh", ["sh", "-c", "rm -Rf \'/tmp/RtmpX\'"], 0x55 /* 20 vars */) = 0\n'
FORK = '7 clone(child_stack=NULL, flags=CLONE_CHILD_CLEARTID|SIGCHLD, child_tidptr=0x7f) = 13\n'


def allowed(which="/usr/bin/which"):
    with open(ALLOWED, encoding="utf-8") as f:
        return starts.read_allowed(f.read(), which)


class Starts(unittest.TestCase):
    def test_the_starts_of_the_port_are_allowed(self):
        self.assertEqual(starts.refused(FIRST + THREAD + PORT, allowed()), [])
        execs, made = starts.starts(FIRST + PORT)
        self.assertEqual([a for _, a in execs][1:], [
            ["sh", "-c", "/usr/bin/which 'uname' 2>/dev/null"], ["/usr/bin/which", "uname"], ["uname", "-a"]])
        self.assertEqual(made, [8, 10])

    def test_another_program_is_refused(self):
        self.assertEqual(starts.refused(FIRST + PORT + RM, allowed()),
                         ['12 ["sh", "-c", "rm -Rf \'/tmp/RtmpX\'"]'])

    def test_a_process_that_runs_no_program_is_refused(self):
        self.assertEqual(starts.refused(FIRST + FORK, allowed()), ["13 ran no program (a fork)"])

    def test_the_which_of_another_machine_is_not_allowed(self):
        self.assertEqual(len(starts.refused(FIRST + PORT, allowed("/bin/which"))), 2)


if __name__ == "__main__":
    unittest.main()
