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
"""The tool and the named forms of a spawn, in their kernel order (tool_spawn.py)."""

import struct
import tempfile
import unittest
from unittest import mock

from nonos_go_probe import fakes, spawn, tool_spawn
from nonos_go_probe.test_calls import ask

RUN, CEIL, BUILD = "/tmp/go/1.1", tool_spawn.LOCAL_CEILING, "/tmp/go/1.1/child/build"
BLOCK = b"\x01nonos-start/1\0cwd=/\0\x01\0compile\0-V"
NAMED, TOOL = tool_spawn.NAMED_FORM, tool_spawn.TOOL_FORM


def request(p, elf=b"compile", root=BUILD, word=NAMED, cert=0, trailer=0, caps=CEIL):
    p.mem.write(0x1000, elf)
    p.mem.write(0x3000, root.encode())
    p.mem.write(0x2000, BLOCK)
    p.mem.write(0x10, struct.pack("<QQQQQQIIIIII", 0x1000, 0, 0x3000, 0, caps, 0x2000, len(elf),
                                  cert, len(root.encode()), trailer, len(BLOCK), word))
    return 0x10


class Forms(unittest.TestCase):
    def setUp(self):
        self.p = fakes.process(5, caps=CEIL | 1 << 44, root=RUN)
        self.t = fakes.thread(self.p)
        self.work = tempfile.TemporaryDirectory()
        self.addCleanup(self.work.cleanup)
        self.m = fakes.machine(self.p, work=self.work.name, pack={"compile": "/pack/compile.elf"})
        self.started = []
        launch = mock.patch.object(tool_spawn.program, "launch", side_effect=self.launch)
        launch.start()
        self.addCleanup(launch.stop)

    def launch(self, path, name, block, caps, parent):
        child = fakes.process(100 + len(self.started), caps=caps, parent=parent)
        self.started.append((path, caps))
        return child, fakes.thread(child)

    def spawn(self, **fields):
        return ask(spawn.spawn, self.m, self.t, request(self.p, **fields))

    def test_a_name_of_the_pack_starts_its_image_rooted_below_the_child_tree(self):
        self.assertEqual(self.spawn(), 100)
        self.assertEqual(self.started, [("/pack/compile.elf", CEIL)])
        self.assertEqual(self.m.procs[100].root, BUILD)
        self.assertIn(f"[TOOL-START] image=compile root={BUILD}", self.m.notes)

    def test_the_tool_form_starts_the_bytes_sent(self):
        self.m.pack = {}
        self.assertEqual(self.spawn(elf=b"\x7fELF hello", word=TOOL, root=RUN + "/child/run.0"), 100)
        with open(self.started[0][0], "rb") as f:
            self.assertEqual(f.read(), b"\x7fELF hello")
        self.assertEqual(self.m.procs[100].root, RUN + "/child/run.0")

    def test_eperm_then_einval_then_enoent(self):
        self.assertEqual(self.spawn(elf=b"nope", word=NAMED | 1 << 20), -22)
        self.assertEqual(self.spawn(elf=b"nope", root=RUN + "/child"), -22)
        self.assertEqual(self.spawn(elf=b"nope"), -2)
        self.assertEqual(self.spawn(word=NAMED | TOOL), -22)
        self.assertEqual(self.spawn(cert=1), -22)
        self.assertEqual(self.spawn(elf=b"c" * 33), -22)
        self.p.root = None
        for word in (NAMED | 1 << 20, NAMED, TOOL):
            self.assertEqual(self.spawn(elf=b"nope", word=word), -1)
        self.assertEqual(self.started, [])

    def test_a_root_outside_the_child_tree_is_einval(self):
        for root in (RUN, RUN + "/child", RUN + "/childx/a", RUN + "/child/a/..", "/tmp/go/1.2/child/a",
                     "child/a", BUILD + "/a=b", BUILD + "/a b"):
            self.assertEqual(self.spawn(root=root), -22, root)
        self.assertEqual(self.spawn(root=BUILD + "/./x/../y"), 100)
        self.assertEqual(self.m.procs[100].root, BUILD + "/y")

    def test_a_fifth_live_child_is_eagain_and_caps_past_the_ceiling_eperm(self):
        self.assertEqual(self.spawn(caps=CEIL | 1 << 44), -1)
        self.assertEqual(self.spawn(caps=1 << 1), -1)
        for _ in range(tool_spawn.TOOL_CHILDREN):
            self.assertGreater(self.spawn(), 0)
        self.assertEqual(self.spawn(), -11)

    def test_each_form_in_its_kernel_order(self):
        tool = {"word": TOOL, "elf": b"\x7fELF hello"}
        self.p.root = None
        self.assertEqual(self.spawn(cert=1, **tool), -22, "the tool form reads its word first")
        self.assertEqual(self.spawn(cert=1), -1, "the named form asks the start rule first")
        self.p.root = RUN
        self.assertEqual(self.spawn(root=RUN, caps=1 << 1), -22, "the rule before step 1")
        self.m.pack, pack = {}, self.m.pack
        self.assertEqual(self.spawn(root=RUN, caps=1 << 1, **tool), -1, "step 1 caps before the root")
        self.m.pack = pack
        for _ in range(tool_spawn.TOOL_CHILDREN):
            self.assertGreater(self.spawn(), 0)
        self.m.pack = {}
        self.assertEqual(self.spawn(root=RUN, caps=1 << 1, **tool), -11, "a fifth child first")
        self.assertEqual(self.spawn(root=RUN), -22)

    def test_the_run_is_normal_before_it_is_compared(self):
        self.p.root = "/tmp//go/./x/../1.1/"
        self.assertEqual(self.spawn(), 100)
        self.assertEqual(self.m.procs[100].root, BUILD)

    def test_a_rooted_caller_is_refused_every_other_form(self):
        self.assertEqual(self.spawn(word=0, cert=24, trailer=24), -1)


if __name__ == "__main__":
    unittest.main()
