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
"""A caller of a tree with a pack, a probe given --pack, is refused the
tool form EPERM after its word and before step 1, as a development kernel
refuses go-test (src/security/local_build/named_only.rs); the named form
of that caller still starts the images of the pack (tool_spawn.py)."""

import tempfile
import unittest
from unittest import mock

from nonos_go_probe import fakes, spawn, tool_spawn
from nonos_go_probe.test_calls import ask
from nonos_go_probe.test_tool_spawn import CEIL, RUN, TOOL, request

HELLO = {"word": TOOL, "elf": b"\x7fELF hello", "root": RUN + "/child/run.0"}


class PackTree(unittest.TestCase):
    def setUp(self):
        self.p = fakes.process(5, caps=CEIL, root=RUN)
        self.work = tempfile.TemporaryDirectory()
        self.addCleanup(self.work.cleanup)
        self.m = fakes.machine(self.p, work=self.work.name, pack={"compile": "/pack/compile.elf"})
        self.started = []
        launch = mock.patch.object(tool_spawn.program, "launch", side_effect=self.launch)
        launch.start()
        self.addCleanup(launch.stop)

    def launch(self, path, name, block, caps, parent):
        self.started.append(path)
        child = fakes.process(100 + len(self.started), caps=caps, parent=parent)
        return child, fakes.thread(child)

    def spawn(self, **fields):
        return ask(spawn.spawn, self.m, fakes.thread(self.p), request(self.p, **fields))

    def test_the_tool_form_is_eperm_after_its_word_and_before_step_one(self):
        self.assertEqual(self.spawn(cert=1, **HELLO), -22, "the word first")
        self.assertEqual(self.spawn(**HELLO), -1)
        for _ in range(tool_spawn.TOOL_CHILDREN):
            self.assertGreater(self.spawn(), 0, "the named form still starts the pack")
        self.assertEqual(self.spawn(**HELLO), -1, "before the fifth child of step 1")
        self.assertEqual(self.started, ["/pack/compile.elf"] * tool_spawn.TOOL_CHILDREN)
        self.assertEqual(self.m.notes.count("spawn refused: errno 1"), 2)

    def test_a_probe_with_no_pack_starts_the_bytes_sent(self):
        self.m.pack = {}
        self.assertEqual(self.spawn(**HELLO), 101)


if __name__ == "__main__":
    unittest.main()
