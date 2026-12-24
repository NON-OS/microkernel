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
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""stop() ends the wrapper and what it started, as qemu-system under nix run;
command() passes --mem on only when it is given."""

import argparse
import os
import subprocess
import time
import unittest

from .guest import command, stop


class StopTest(unittest.TestCase):
    def test_a_grandchild_ends_with_the_wrapper(self):
        # The wrapper starts a long child and waits on it, as `nix run` does.
        proc = subprocess.Popen(["sh", "-c", "sleep 300 & echo $!; wait"],
                                stdout=subprocess.PIPE, start_new_session=True, text=True)
        child = int(proc.stdout.readline())
        stop(proc)
        for _ in range(50):
            try:
                os.kill(child, 0)
            except ProcessLookupError:
                return
            time.sleep(0.1)
        self.fail(f"pid {child} outlived stop()")


class CommandTest(unittest.TestCase):
    def args(self, **kw):
        base = dict(image="x.img", smp=1, net="isolated", size="1280x800")
        return argparse.Namespace(**{**base, **kw})

    def test_no_mem_keeps_the_wrapper_default(self):
        self.assertNotIn("--mem", command(self.args(), "s.log"))
        self.assertNotIn("--mem", command(self.args(mem=None), "s.log"))

    def test_mem_is_passed_on(self):
        cmd = command(self.args(smp=1, mem="256M"), "s.log")
        self.assertEqual(cmd[cmd.index("--mem") + 1], "256M")
        self.assertEqual(cmd[cmd.index("--smp") + 1], "1")


if __name__ == "__main__":
    unittest.main()
