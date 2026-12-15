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
"""The file service as the probe answers it: one request frame in, one
reply frame out, for a caller that names its own pid and holds FileSystem.
An operation the probe has no answer for is refused with EINVAL and
counted with the unanswered calls, so the report names it and the run
fails."""

from . import handle_ops, wire
from .budget import Budget
from .changes import Changes
from .handles import Handles
from .paths import Paths, status

BY_HANDLE = (wire.CLOSE, wire.READ, wire.WRITE, wire.SEEK, wire.PREAD, wire.PWRITE, wire.LOCK)
CHANGES = (wire.MKDIR, wire.UNLINK, wire.RENAME, wire.RMDIR, wire.TRUNCATE, wire.CHMOD,
           wire.SETTIMES)


class Vfs:
    def __init__(self, root, note, miss):
        self.miss = miss
        self.paths = Paths(root, note)
        self.budget = Budget(self.paths.root)
        self.changes = Changes(self.paths, self.budget)
        self.handles = Handles(self.paths, self.budget)
        self.ops = {}

    def call(self, sender, owner, may, frame, root=None):
        """The reply to frame from thread sender of process owner; may says
        whether that process holds FileSystem, root is its file root, None
        for the whole store. None for a frame the service does not decode."""
        try:
            op, flags, rid, payload = wire.request(frame)
        except wire.Malformed:
            return None
        self.ops[op] = self.ops.get(op, 0) + 1
        try:
            out = self.answer(op, sender, owner, may, payload, root)
        except OSError as err:
            out = status(err)
        if isinstance(out, int):
            return wire.reply(op, flags, rid, out)
        return wire.reply(op, flags, rid, 0, out)

    def answer(self, op, sender, owner, may, payload, root=None):
        if not may:
            return wire.EACCES
        if len(payload) < 4:
            return wire.EINVAL
        if int.from_bytes(payload[:4], "little") != sender:
            return wire.EACCES
        rest = payload[4:]
        if op in BY_HANDLE:
            found = self.handles.get(owner, rest)
            return handle_ops.serve(self.handles, op, *found) if found else wire.EBADF
        if op not in (wire.OPEN, wire.STAT, wire.LIST, wire.DIRSTAT) + CHANGES:
            self.miss(f"file-operation-{op}")
            return wire.EINVAL
        named = wire.path(rest)
        path = named and wire.normal(named[0])
        if not path:
            return wire.EINVAL
        if not (below(root, path) and (op != wire.RENAME or below(root, moved(named[1])))):
            return wire.ENOENT
        if op == wire.OPEN:
            if len(named[1]) < 4:
                return wire.EINVAL
            return self.handles.open(owner, path, int.from_bytes(named[1][:4], "little"))
        if op == wire.STAT:
            return self.paths.stat(path)
        if op == wire.LIST:
            return self.paths.list(path)
        if op == wire.DIRSTAT:
            return self.paths.dirstat(path)
        return self.changes.change(op, owner, path, named[1]) or b""


def moved(rest):
    """The normal destination path of a rename, or None."""
    named = wire.path(rest)
    return named and wire.normal(named[0])


def below(root, path):
    """Whether a process held at root reaches path: the root or a name below
    it, as the service holds a rooted process (None reaches the store)."""
    if root is None:
        return True
    return bool(path) and (path == root or path.startswith(root.rstrip("/") + "/"))
