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
"""A store in a temporary directory and the frames to ask it with, for the
tests of the file service of the probe."""

import os
import struct
import tempfile
import unittest

from nonos_go_probe import wire
from nonos_go_probe.vfs import Vfs

PID = 77


def frame(op, body, pid=PID):
    payload = struct.pack("<I", pid) + body
    return struct.pack("<IHHHHII", wire.MAGIC, 1, op, 0, 0, 9, len(payload)) + payload


def named(path, more=b""):
    return bytes([len(path)]) + path.encode() + more


class Store(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.notes, self.missed = [], []
        self.vfs = Vfs(self.dir.name, self.notes.append, self.missed.append)

    def ask(self, op, body, pid=PID, may=True):
        out = self.vfs.call(pid, pid, may, frame(op, body, pid))
        return struct.unpack_from("<i", out, 20)[0], out[24:]

    def open(self, path, flags, pid=PID):
        status, body = self.ask(wire.OPEN, named(path, struct.pack("<I", flags)), pid)
        return status if status else struct.unpack("<I", body)[0]

    def put(self, path, data):
        full = self.dir.name + path
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "wb") as f:
            f.write(data)
